use bevy::prelude::*;
use bevy::sprite::Text2dShadow;

use crate::board::doctrines::{
    APEX_LEVEL, ApexReached, ChooseDoctrine, DOCTRINE_LEVEL, Doctrine, pending_doctrine,
};
use crate::board::levels::Specialization;
use crate::board::monastery_doctrines::FallenRelic;
use crate::board::refinements::{Refinement, RefinementSlot};
use crate::board::specialization_view::{
    SpecializationOfferSet, awaiting_choice, specialization_offer,
};
use crate::board::tower_doctrines::BurningGround;
use crate::board::view::construction_image_path;
use crate::board::{Board, Construction, ConstructionKind, Lot, lot_center};
use crate::cards::CardId;
use crate::cards::effects::PlayerCards;
use crate::cards::fusions::FusionSight;
use crate::core::balance::Balance;
use crate::core::grid::tile_center;
use crate::rounds::RunPhase;
use crate::rounds::decisions::PendingDecision;
use crate::ui::action_panel::OpenPanel;
use crate::ui::choice_view::{
    ChoiceMade, ChoiceNote, ChoiceOffer, ChoiceOption, ChoiceReveal, ChoiceScreenSet,
    PendingChoice, offer_choice,
};
use crate::ui::hand_view::CardArt;
use crate::units::burning::Burning;
use crate::units::combat::EffectLifetime;
use crate::units::control::Stunned;
use crate::units::{Faction, Team, UnitKind, spawn_unit};
use crate::world::map::TILE;
use crate::world::sprites::Sheet;

pub struct DoctrineViewPlugin;

impl Plugin for DoctrineViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                (offer_doctrine, pick_doctrine)
                    .after(SpecializationOfferSet)
                    .before(ChoiceScreenSet),
                (announce_apex, rise_notices),
            ),
        );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && let Some(demo) = std::env::var("JUEGO_DEMO")
                .ok()
                .and_then(|name| DoctrineDemo::named(&name))
        {
            app.insert_resource(demo).add_systems(
                Update,
                (hold_wildfire, run_doctrine_demo)
                    .chain()
                    .before(offer_doctrine),
            );
        }
    }
}

fn doctrine_choices(phase: RunPhase, board: &Board) -> Option<(Lot, Construction, [Doctrine; 2])> {
    let earlier = awaiting_choice(phase, board).is_some()
        || crate::board::refinements::pending_refinement(board).is_some();
    (phase == RunPhase::Planning && !earlier)
        .then(|| pending_doctrine(board))
        .flatten()
}

pub fn doctrine_offer(phase: RunPhase, board: &Board) -> Option<ChoiceOffer> {
    let (_, construction, options) = doctrine_choices(phase, board)?;
    let kind = construction.kind;
    Some(ChoiceOffer {
        ribbon: "Doutrina".into(),
        title: format!(
            "{} chegou ao nível {}: escolha uma Doutrina",
            kind.name(),
            construction.level
        ),
        badge: format!("Nível {DOCTRINE_LEVEL}"),
        hint: PendingDecision::Doctrine.hint().into(),
        options: options
            .iter()
            .map(|doctrine| ChoiceOption {
                closed: None,
                hint: None,
                name: doctrine.name().into(),
                text: doctrine.text().into(),
                art: CardArt::image(construction_image_path(kind)),
                notes: vec![ChoiceNote {
                    title: format!("Ápice no nível {APEX_LEVEL}"),
                    text: doctrine.apex_text().into(),
                }],
            })
            .collect(),
    })
}

pub fn picked_doctrine(phase: RunPhase, board: &Board, option: usize) -> Option<ChooseDoctrine> {
    let (lot, _, options) = doctrine_choices(phase, board)?;
    let doctrine = *options.get(option)?;
    Some(ChooseDoctrine { lot, doctrine })
}

fn hinted_offer(phase: RunPhase, board: &Board, sight: &FusionSight) -> Option<ChoiceOffer> {
    let (_, _, options) = doctrine_choices(phase, board)?;
    let mut offer = doctrine_offer(phase, board)?;
    for (option, doctrine) in offer.options.iter_mut().zip(options) {
        option.hint = sight.doctrine_hint(doctrine, board);
    }
    Some(offer)
}

fn offer_doctrine(
    phase: Res<State<RunPhase>>,
    board: Res<Board>,
    sight: FusionSight,
    mut pending: ResMut<PendingChoice>,
) {
    if board.is_changed() || phase.is_changed() || sight.changed() {
        let offer = hinted_offer(*phase.get(), &board, &sight);
        offer_choice(&mut pending, PendingDecision::Doctrine, offer);
    }
}

fn pick_doctrine(
    phase: Res<State<RunPhase>>,
    board: Res<Board>,
    mut picks: MessageReader<ChoiceMade>,
    mut choices: MessageWriter<ChooseDoctrine>,
) {
    let options = picks
        .read()
        .filter_map(|pick| pick.option_of(PendingDecision::Doctrine));
    for option in options {
        choices.write_batch(picked_doctrine(*phase.get(), &board, option));
    }
}

const NOTICE_SECS: f32 = 2.8;
const NOTICE_RISE_PER_SEC: f32 = 22.0;
const NOTICE_OFFSET: Vec2 = Vec2::new(0.0, 70.0);
const NOTICE_Z: f32 = 61.0;
const NOTICE_FONT: f32 = 34.0;
const NOTICE_COLOR: Color = Color::srgb(1.0, 0.84, 0.3);
const GLOW_PATH: &str = "tiny_swords/Units/Blue Units/Monk/Heal_Effect.png";
const GLOW_FRAME: u32 = 192;
const GLOW_FRAMES: usize = 11;
const GLOW_FPS: f32 = 10.0;
const GLOW_SCALE: f32 = 1.4;

#[derive(Component)]
struct Celebration;

fn announce_apex(
    mut commands: Commands,
    mut reached: MessageReader<ApexReached>,
    board: Res<Board>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    for apex in reached.read() {
        let center = lot_center(board.size(), apex.lot);
        let notice = format!("Ápice: {}!", apex.doctrine.name());
        celebrate(&mut commands, &asset_server, &mut layouts, center, notice);
    }
}

pub fn celebrate(
    commands: &mut Commands,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    center: Vec2,
    notice: String,
) {
    commands.spawn((
        Name::new("Celebration"),
        Celebration,
        Text2d::new(notice),
        TextFont::from_font_size(NOTICE_FONT),
        TextColor(NOTICE_COLOR),
        TextLayout::justify(Justify::Center),
        Text2dShadow {
            offset: Vec2::new(2.0, -2.0),
            color: Color::BLACK.with_alpha(0.9),
        },
        Transform::from_translation((center + NOTICE_OFFSET).extend(NOTICE_Z)),
        EffectLifetime(Timer::from_seconds(NOTICE_SECS, TimerMode::Once)),
    ));
    spawn_lot_glow(commands, asset_server, layouts, center, Color::WHITE);
}

pub fn spawn_lot_glow(
    commands: &mut Commands,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    center: Vec2,
    color: Color,
) {
    let sheet = Sheet::load(
        asset_server,
        layouts,
        GLOW_PATH,
        UVec2::splat(GLOW_FRAME),
        GLOW_FRAMES,
    );
    commands.spawn((
        Name::new("LotGlow"),
        Sprite {
            color,
            ..sheet.sprite(0)
        },
        sheet.animation(GLOW_FPS),
        Transform::from_translation(center.extend(NOTICE_Z - 1.0))
            .with_scale(Vec3::splat(GLOW_SCALE)),
        EffectLifetime(Timer::from_seconds(
            GLOW_FRAMES as f32 / GLOW_FPS,
            TimerMode::Once,
        )),
    ));
}

fn rise_notices(time: Res<Time>, mut notices: Query<&mut Transform, With<Celebration>>) {
    for mut transform in &mut notices {
        transform.translation.y += NOTICE_RISE_PER_SEC * time.delta_secs();
    }
}

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
enum DoctrineDemo {
    Choice,
    Specialization,
    Tree,
    Marks,
}

impl DoctrineDemo {
    fn named(name: &str) -> Option<Self> {
        match name {
            "doctrine" => Some(Self::Choice),
            "specialize-doctrines" => Some(Self::Specialization),
            "doctrine-tree" => Some(Self::Tree),
            "doctrine-marks" => Some(Self::Marks),
            _ => None,
        }
    }
}

const DEMO_FRAME: u32 = 30;
const DEMO_LOT: Lot = Lot::new(0, 2);
const TREE_LOT: Lot = Lot::new(1, 1);

const MARKS_ROW: i32 = 9;
const MARKS_SECS: f32 = 60.0;

fn spawn_doctrine_marks(commands: &mut Commands) {
    let at = |x: i32| tile_center(IVec2::new(x, MARKS_ROW));
    let mut foe = |x| {
        spawn_unit(
            commands,
            UnitKind::Warrior,
            Team::Enemy,
            Faction::Red,
            at(x),
        )
    };
    let [stunned, burning, tower] = [foe(12), foe(24), foe(27)];
    commands.entity(stunned).insert(Stunned {
        remaining: MARKS_SECS,
    });
    commands.entity(burning).insert(Burning {
        remaining: MARKS_SECS,
    });
    commands.spawn((
        BurningGround {
            tower,
            damage: 0.0,
            remaining: MARKS_SECS,
            radius: TILE,
            next_tick: MARKS_SECS,
        },
        Transform::from_translation(at(15).extend(0.0)),
    ));
    commands.spawn((
        FallenRelic {
            remaining: MARKS_SECS,
            heal_per_sec: 0.0,
            radius: 2.0 * TILE,
        },
        Transform::from_translation(at(18).extend(0.0)),
    ));
}

fn hold_wildfire(
    mut held: Local<bool>,
    demo: Res<DoctrineDemo>,
    balance: Res<Balance>,
    mut cards: ResMut<PlayerCards>,
) {
    if *demo == DoctrineDemo::Choice && !*held {
        *held = true;
        let slots = balance.cards.max_power_slots;
        cards.collection.take_power(CardId::Wildfire, slots);
    }
}

fn run_doctrine_demo(
    mut commands: Commands,
    mut frame: Local<u32>,
    demo: Res<DoctrineDemo>,
    sight: FusionSight,
    phase: Res<State<RunPhase>>,
    mut board: ResMut<Board>,
    mut reveal: ResMut<ChoiceReveal>,
    mut open: ResMut<OpenPanel>,
    mut reached: MessageWriter<ApexReached>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    let archery = Construction {
        refinement: RefinementSlot::Chosen(Refinement::Cadence),
        ..Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows)
    };
    let offer = match *demo {
        DoctrineDemo::Choice => {
            board.place(
                DEMO_LOT,
                Construction {
                    level: DOCTRINE_LEVEL,
                    ..archery
                },
            );
            hinted_offer(*phase.get(), &board, &sight)
        }
        DoctrineDemo::Specialization => {
            board.place(
                DEMO_LOT,
                Construction::at_level(ConstructionKind::Archery, 3),
            );
            specialization_offer(*phase.get(), &board)
        }
        DoctrineDemo::Tree => {
            board.place(
                TREE_LOT,
                Construction {
                    level: APEX_LEVEL,
                    doctrine: Some(Doctrine::Furnace),
                    ..archery
                },
            );
            *open = OpenPanel::Lot(TREE_LOT);
            None
        }
        DoctrineDemo::Marks => {
            spawn_doctrine_marks(&mut commands);
            None
        }
    };
    if *demo == DoctrineDemo::Tree {
        reached.write(ApexReached {
            lot: TREE_LOT,
            doctrine: Doctrine::Furnace,
        });
    }
    if let Some(offer) = offer {
        *reveal = ChoiceReveal::settled(&offer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ripe_board() -> Board {
        let mut board = Board::default();
        board.place(
            DEMO_LOT,
            Construction {
                level: DOCTRINE_LEVEL,
                ..Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows)
            },
        );
        board
    }

    #[test]
    fn the_offer_shows_both_doctrines_with_the_text_of_their_apex() {
        let offer = doctrine_offer(RunPhase::Planning, &ripe_board()).unwrap();
        let names: Vec<&str> = offer.options.iter().map(|o| o.name.as_str()).collect();
        assert_eq!(names, vec!["Brasa", "Fornalha"]);
        assert_eq!(offer.options[0].notes[0].text, Doctrine::Ember.apex_text());
        assert_eq!(doctrine_offer(RunPhase::Battle, &ripe_board()), None);
    }

    #[test]
    fn the_doctrine_waits_for_the_other_choices_of_the_board() {
        let mut board = ripe_board();
        board.place(
            Lot::new(2, 2),
            Construction::at_level(ConstructionKind::Tower, 3),
        );
        assert_eq!(doctrine_offer(RunPhase::Planning, &board), None);
        assert_eq!(picked_doctrine(RunPhase::Planning, &board, 0), None);
    }

    #[test]
    fn the_picked_card_becomes_the_doctrine_of_that_building() {
        let board = ripe_board();
        assert_eq!(
            picked_doctrine(RunPhase::Planning, &board, 1),
            Some(ChooseDoctrine {
                lot: DEMO_LOT,
                doctrine: Doctrine::Furnace,
            })
        );
        assert_eq!(picked_doctrine(RunPhase::Planning, &board, 2), None);
    }
}
