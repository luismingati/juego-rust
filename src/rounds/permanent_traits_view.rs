use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::cards::decree_choice::DecreeChoice;
use crate::core::balance::Balance;
use crate::rounds::calendar::BossHistory;
use crate::rounds::trait_choice::TraitChoice;
use crate::rounds::traits::{PermanentTraits, TraitBalance, WaveTrait, WaveTraits};
use crate::rounds::{RoundState, RunPhase, WaveSchedule};
use crate::ui::hud::{HudBadgeSlot, TOP_BAR_HEIGHT};
use crate::ui::kit::{ALERT_INK, INK, Skin, set_display, skin_image, text};
use crate::ui::wave_preview::trait_label;

pub struct PermanentTraitsViewPlugin;

impl Plugin for PermanentTraitsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (attach_trait_row, fill_trait_row, show_trait_rules).chain(),
        );
        if std::env::var("JUEGO_SCREENSHOT").is_err() {
            return;
        }
        if let Some(demo) = std::env::var("JUEGO_DEMO")
            .ok()
            .and_then(|name| TraitDemo::named(&name))
        {
            app.insert_resource(demo)
                .add_systems(Update, run_trait_demo.after(show_trait_rules));
        }
    }
}

#[derive(Component)]
struct PermanentTraitRow;

#[derive(Component)]
struct TraitBadge;

#[derive(Component)]
struct TraitRule;

const BADGE_SIZE: f32 = 32.0;
const RULE_WIDTH: f32 = 250.0;
const RULE_TOP: f32 = TOP_BAR_HEIGHT - 8.0;

pub fn rule_lines(wave_trait: WaveTrait, balance: &TraitBalance) -> [String; 2] {
    [
        format!("{} · permanente", trait_label(wave_trait)),
        wave_trait.rule(balance),
    ]
}

fn attach_trait_row(mut commands: Commands, slots: Query<Entity, Added<HudBadgeSlot>>) {
    for slot in &slots {
        commands.spawn((
            Name::new("PermanentTraits"),
            PermanentTraitRow,
            Node {
                column_gap: Val::Px(8.0),
                margin: UiRect::left(Val::Px(16.0)),
                ..default()
            },
            ChildOf(slot),
        ));
    }
}

fn fill_trait_row(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    balance: Res<Balance>,
    permanent: Res<PermanentTraits>,
    rows: Query<(Entity, Ref<PermanentTraitRow>)>,
) {
    for (row, added) in &rows {
        if !permanent.is_changed() && !added.is_added() {
            continue;
        }
        commands
            .entity(row)
            .despawn_children()
            .with_children(|row| {
                for wave_trait in permanent.iter() {
                    spawn_badge(row, &asset_server, wave_trait, &balance.traits);
                }
            });
    }
}

fn spawn_badge(
    row: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    wave_trait: WaveTrait,
    balance: &TraitBalance,
) {
    let [name, rule] = rule_lines(wave_trait, balance);
    row.spawn((
        Name::new(wave_trait.name()),
        TraitBadge,
        Hovered::default(),
        ImageNode::new(asset_server.load(wave_trait.icon_path())),
        Node {
            width: Val::Px(BADGE_SIZE),
            height: Val::Px(BADGE_SIZE),
            ..default()
        },
    ))
    .with_children(|badge| {
        badge
            .spawn((
                TraitRule,
                Node {
                    display: Display::None,
                    position_type: PositionType::Absolute,
                    top: Val::Px(RULE_TOP),
                    left: Val::Px(0.0),
                    width: Val::Px(RULE_WIDTH),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    padding: UiRect::axes(Val::Px(20.0), Val::Px(16.0)),
                    ..default()
                },
                skin_image(asset_server, Skin::Paper),
                GlobalZIndex(9),
                Pickable::IGNORE,
            ))
            .with_children(|lines| {
                lines.spawn((text(name, 15.0, ALERT_INK), Pickable::IGNORE));
                lines.spawn((text(rule, 14.0, INK), Pickable::IGNORE));
            });
    });
}

fn show_trait_rules(
    badges: Query<(&Hovered, &Children), (With<TraitBadge>, Changed<Hovered>)>,
    mut rules: Query<&mut Node, With<TraitRule>>,
) {
    for (hovered, children) in &badges {
        for child in children.iter() {
            if let Ok(mut rule) = rules.get_mut(child) {
                set_display(&mut rule, hovered.get());
            }
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
enum TraitDemo {
    Choice,
    Badges,
    Spoils,
}

impl TraitDemo {
    fn named(name: &str) -> Option<Self> {
        match name {
            "trait-choice" => Some(Self::Choice),
            "permanent-traits" => Some(Self::Badges),
            "reign-spoils" => Some(Self::Spoils),
            _ => None,
        }
    }
}

const DEMO_FRAME: u32 = 30;
const DEMO_BOSS_ROUND: u32 = 15;
const DEMO_RULE_FRAME: u32 = DEMO_FRAME + 5;
const DEMO_PERMANENT: [WaveTrait; 3] = [WaveTrait::Vengeful, WaveTrait::Swift, WaveTrait::Profane];
const DEMO_CHOICE: [WaveTrait; 2] = [WaveTrait::Armored, WaveTrait::Miserly];

#[allow(clippy::too_many_arguments)]
fn run_trait_demo(
    mut frame: Local<u32>,
    demo: Res<TraitDemo>,
    mut permanent: ResMut<PermanentTraits>,
    mut choice: ResMut<TraitChoice>,
    mut decrees: ResMut<DecreeChoice>,
    mut round: ResMut<RoundState>,
    mut bosses: ResMut<BossHistory>,
    mut schedule: ResMut<WaveSchedule>,
    mut next: ResMut<NextState<RunPhase>>,
    mut rules: Query<&mut Node, With<TraitRule>>,
) {
    *frame += 1;
    if *frame == DEMO_RULE_FRAME && *demo == TraitDemo::Badges {
        if let Some(mut rule) = rules.iter_mut().next() {
            set_display(&mut rule, true);
        }
        return;
    }
    if *frame != DEMO_FRAME {
        return;
    }
    let owned = match demo.into_inner() {
        TraitDemo::Choice => {
            *choice = TraitChoice::offering(DEMO_CHOICE);
            *decrees = DecreeChoice::default();
            1
        }
        TraitDemo::Badges => DEMO_PERMANENT.len(),
        TraitDemo::Spoils => {
            round.round = DEMO_BOSS_ROUND;
            bosses.record_fall(DEMO_BOSS_ROUND);
            next.set(RunPhase::Spoils);
            DEMO_PERMANENT.len()
        }
    };
    for wave_trait in &DEMO_PERMANENT[..owned] {
        permanent.add(*wave_trait);
    }
    let drawn = WaveTraits::one(WaveTrait::Armored).with(WaveTrait::Miserly);
    schedule.plan = schedule
        .plan
        .take()
        .map(|plan| plan.with_traits(drawn).with_permanent_traits(*permanent));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rule_shows_only_under_the_pointer() {
        let mut app = App::new();
        app.add_systems(Update, show_trait_rules);
        let rule = app
            .world_mut()
            .spawn((
                TraitRule,
                Node {
                    display: Display::None,
                    ..default()
                },
            ))
            .id();
        let badge = app
            .world_mut()
            .spawn((TraitBadge, Hovered(true)))
            .add_child(rule)
            .id();
        let display = |app: &App| app.world().get::<Node>(rule).unwrap().display;
        app.update();
        assert_eq!(display(&app), Display::Flex);
        app.world_mut().entity_mut(badge).insert(Hovered(false));
        app.update();
        assert_eq!(display(&app), Display::None);
    }

    #[test]
    fn the_badge_explains_the_name_and_the_rule_of_the_trait() {
        assert_eq!(
            rule_lines(WaveTrait::Swift, &TraitBalance::default()),
            [
                "Onda Veloz · permanente",
                "Inimigos andam e atacam 25% mais rápido"
            ]
        );
    }
}
