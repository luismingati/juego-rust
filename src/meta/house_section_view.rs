use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::board::ConstructionKind;
use crate::board::view::construction_image_path;
use crate::core::balance::Balance;
use crate::meta::choice_plate::{choice_plate, closed_plate, plate_node};
use crate::meta::council_view::{CouncilSection, CouncilViewSet, section_body};
use crate::meta::house_rules::{ChooseRuleVariant, HouseRule, RuleVariant};
use crate::meta::lineage::{ChooseLineage, Lineage, LineageBalance, is_unlocked};
use crate::meta::loadout::RunLoadout;
use crate::meta::mastery::{
    EXCLUSIVE_CARD_WINS, MasteryMilestone, next_milestone, unlocks_alternative,
};
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;
use crate::ui::kit::{INK, MUTED_INK, Skin, skin_image, text};

pub struct HouseSectionViewPlugin;

impl Plugin for HouseSectionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_rule_plate)
            .add_systems(
                OnEnter(RunPhase::Council),
                fill_house_section.in_set(CouncilViewSet::Sections),
            )
            .add_systems(Update, draw_house_cards.run_if(in_state(RunPhase::Council)));
    }
}

#[derive(Component)]
struct HouseCards;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct RulePlate(HouseRule);

const CARD_SIZE: Vec2 = Vec2::new(300.0, 226.0);
const CARD_ART_SIZE: f32 = 58.0;
const PIP_SIZE: f32 = 12.0;
const LOCKED_ART: Color = Color::srgba(0.25, 0.22, 0.2, 0.55);
const RULE_INK: Color = Color::srgb(0.45, 0.22, 0.08);
const PIP_EDGE: Color = Color::srgb(0.54, 0.35, 0.0);
const PIP_FILL: Color = Color::srgb(0.89, 0.65, 0.1);
const CHOSEN_GLOW: Color = Color::srgb(1.0, 0.82, 0.25);
const CLOSED_RULE: &str = "Abre na 1ª vitória com ela";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleChoice {
    pub rule: HouseRule,
    pub open: bool,
    pub chosen: bool,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HouseCard {
    pub lineage: Lineage,
    pub wins: u32,
    pub note: String,
    pub art: ConstructionKind,
    pub rules: Vec<RuleChoice>,
}

impl HouseCard {
    fn chosen(&self) -> bool {
        self.rules.iter().any(|rule| rule.chosen)
    }
}

pub fn mastery_note(lineage: Lineage, wins: u32) -> String {
    let card = lineage.exclusive_card().def().name;
    match next_milestone(wins) {
        Some(MasteryMilestone::AlternativeRule) => "Vença com ela: abre a outra regra".to_string(),
        Some(MasteryMilestone::ExclusiveCard) => {
            format!("{wins} de {EXCLUSIVE_CARD_WINS} vitórias: abre a carta {card}")
        }
        None => format!("{wins} vitórias · carta {card}"),
    }
}

pub fn house_card(
    lineage: Lineage,
    profile: &Profile,
    loadout: &RunLoadout,
    balance: &LineageBalance,
) -> HouseCard {
    let wins = profile.house_wins.of(lineage);
    if !is_unlocked(lineage, profile) {
        return HouseCard {
            lineage,
            wins,
            note: lineage.unlock().describe(),
            art: HouseRule::original(lineage).starting_construction(),
            rules: Vec::new(),
        };
    }
    let chosen = loadout.rule();
    let rules: Vec<RuleChoice> = RuleVariant::ALL
        .into_iter()
        .map(|variant| {
            let rule = HouseRule { lineage, variant };
            let open = variant == RuleVariant::Original || unlocks_alternative(wins);
            RuleChoice {
                rule,
                open,
                chosen: rule == chosen,
                detail: if open {
                    rule.describe(balance)
                } else {
                    CLOSED_RULE.to_string()
                },
            }
        })
        .collect();
    let shown = if chosen.lineage == lineage {
        chosen
    } else {
        HouseRule::original(lineage)
    };
    HouseCard {
        lineage,
        wins,
        note: mastery_note(lineage, wins),
        art: shown.starting_construction(),
        rules,
    }
}

fn fill_house_section(mut commands: Commands, sections: Query<(Entity, &CouncilSection)>) {
    let Some(body) = section_body(&sections, CouncilSection::House) else {
        return;
    };
    commands.entity(body).with_child((
        HouseCards,
        Node {
            column_gap: Val::Px(12.0),
            ..default()
        },
    ));
}

fn draw_house_cards(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    profile: Res<Profile>,
    loadout: Res<RunLoadout>,
    balance: Res<Balance>,
    rows: Query<(Entity, Ref<HouseCards>)>,
) {
    for (row, marker) in &rows {
        if !(marker.is_added() || loadout.is_changed() || profile.is_changed()) {
            continue;
        }
        commands
            .entity(row)
            .despawn_related::<Children>()
            .with_children(|row| {
                for lineage in Lineage::ALL {
                    let card = house_card(lineage, &profile, &loadout, &balance.lineages);
                    spawn_house_card(row, &asset_server, card);
                }
            });
    }
}

fn spawn_house_card(row: &mut ChildSpawnerCommands, asset_server: &AssetServer, card: HouseCard) {
    let glow = if card.chosen() {
        BoxShadow::new(
            CHOSEN_GLOW,
            Val::ZERO,
            Val::ZERO,
            Val::Px(3.0),
            Val::Px(9.0),
        )
    } else {
        BoxShadow::default()
    };
    row.spawn((
        Name::new(card.lineage.name()),
        Node {
            width: Val::Px(CARD_SIZE.x),
            height: Val::Px(CARD_SIZE.y),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.0),
            padding: UiRect::new(Val::Px(18.0), Val::Px(18.0), Val::Px(14.0), Val::Px(20.0)),
            border_radius: BorderRadius::all(Val::Px(16.0)),
            ..default()
        },
        skin_image(asset_server, Skin::Paper),
        glow,
    ))
    .with_children(|paper| {
        spawn_card_header(paper, asset_server, &card);
        paper
            .spawn(Node {
                column_gap: Val::Px(6.0),
                flex_grow: 1.0,
                ..default()
            })
            .with_children(|plates| {
                for rule in card.rules {
                    spawn_rule_plate(plates, rule);
                }
            });
    });
}

fn spawn_card_header(
    paper: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    card: &HouseCard,
) {
    let unlocked = !card.rules.is_empty();
    let (art_tint, name_ink, note_ink) = if unlocked {
        (Color::WHITE, INK, RULE_INK)
    } else {
        (LOCKED_ART, MUTED_INK, MUTED_INK)
    };
    paper
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|header| {
            header.spawn((
                ImageNode::new(asset_server.load(construction_image_path(card.art)))
                    .with_color(art_tint),
                Node {
                    width: Val::Px(CARD_ART_SIZE),
                    height: Val::Px(CARD_ART_SIZE),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            header
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 1.0,
                    min_width: Val::Px(0.0),
                    ..default()
                })
                .with_children(|words| {
                    words
                        .spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|line| {
                            line.spawn(text(card.lineage.name(), 18.0, name_ink));
                            if unlocked {
                                spawn_pips(line, card.wins);
                            }
                        });
                    words.spawn(text(&card.note, 13.0, note_ink));
                });
        });
}

fn spawn_pips(line: &mut ChildSpawnerCommands, wins: u32) {
    line.spawn(Node {
        column_gap: Val::Px(3.0),
        ..default()
    })
    .with_children(|pips| {
        for pip in 0..EXCLUSIVE_CARD_WINS {
            let fill = if pip < wins { PIP_FILL } else { Color::NONE };
            pips.spawn((
                Node {
                    width: Val::Px(PIP_SIZE),
                    height: Val::Px(PIP_SIZE),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(fill),
                BorderColor::all(PIP_EDGE),
            ));
        }
    });
}

fn spawn_rule_plate(plates: &mut ChildSpawnerCommands, choice: RuleChoice) {
    let node = Node {
        flex_basis: Val::Px(0.0),
        flex_grow: 1.0,
        min_width: Val::Px(0.0),
        ..plate_node()
    };
    let (title_ink, detail_ink) = if choice.open {
        (INK, RULE_INK)
    } else {
        (MUTED_INK, MUTED_INK)
    };
    let mut plate = plates.spawn(node);
    if choice.open {
        plate.insert((RulePlate(choice.rule), choice_plate(choice.chosen)));
    } else {
        plate.insert(closed_plate());
    }
    plate.with_children(|plate| {
        plate.spawn(text(choice.rule.variant.name(), 15.0, title_ink));
        plate.spawn(text(choice.detail, 13.0, detail_ink));
    });
}

fn press_rule_plate(
    activate: On<Activate>,
    plates: Query<&RulePlate>,
    mut houses: MessageWriter<ChooseLineage>,
    mut variants: MessageWriter<ChooseRuleVariant>,
) {
    if let Ok(RulePlate(rule)) = plates.get(activate.event().entity) {
        houses.write(ChooseLineage(rule.lineage));
        variants.write(ChooseRuleVariant(rule.variant));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cards(profile: &Profile, loadout: &RunLoadout) -> Vec<HouseCard> {
        Lineage::ALL
            .into_iter()
            .map(|lineage| house_card(lineage, profile, loadout, &LineageBalance::default()))
            .collect()
    }

    #[test]
    fn a_locked_house_only_tells_how_to_unlock_it() {
        let cards = cards(&Profile::default(), &RunLoadout::default());
        let unlocked: Vec<bool> = cards.iter().map(|card| !card.rules.is_empty()).collect();
        assert_eq!(unlocked, [true, false, false, false]);
        assert_eq!(cards[1].note, "Chegue ao dia 8.");
        assert_eq!(cards[2].note, "Vença uma run.");
        assert_eq!(cards[3].note, "Vença no Brasão II.");
    }

    #[test]
    fn the_alternative_stays_closed_until_the_first_win_with_the_house() {
        let mut profile = Profile::default();
        let closed = &cards(&profile, &RunLoadout::default())[0].rules[1];
        assert!(!closed.open);
        assert_eq!(closed.detail, CLOSED_RULE);
        profile.house_wins.add(Lineage::Iron);
        let open = &cards(&profile, &RunLoadout::default())[0].rules[1];
        assert!(open.open && !open.chosen);
        assert_ne!(open.detail, CLOSED_RULE);
    }

    #[test]
    fn the_note_points_to_the_next_milestone() {
        let note = |wins| mastery_note(Lineage::Bow, wins);
        assert_eq!(note(0), "Vença com ela: abre a outra regra");
        assert_eq!(note(1), "1 de 3 vitórias: abre a carta Olho de águia");
        assert_eq!(note(2), "2 de 3 vitórias: abre a carta Olho de águia");
        assert_eq!(note(3), "3 vitórias · carta Olho de águia");
    }

    #[test]
    fn the_art_follows_the_rule_that_was_chosen() {
        let mut profile = Profile {
            best_round: 9,
            ..Profile::default()
        };
        profile.house_wins.add(Lineage::Bow);
        let mut loadout = RunLoadout {
            lineage: Lineage::Bow,
            ..RunLoadout::default()
        };
        let original = cards(&profile, &loadout)[1].clone();
        assert_eq!(original.art, ConstructionKind::Archery);
        assert!(original.chosen() && original.rules[0].chosen);
        loadout.variant = RuleVariant::Alternative;
        let alternative = cards(&profile, &loadout)[1].clone();
        assert_eq!(alternative.art, ConstructionKind::Tower);
        assert!(alternative.rules[1].chosen && !alternative.rules[0].chosen);
        assert!(!cards(&profile, &loadout)[0].chosen());
    }
}
