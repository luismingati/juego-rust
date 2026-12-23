use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::levels::specialization_options;
use crate::board::{Board, Construction, ConstructionKind};
use crate::buildings::{Building, BuildingKind};
use crate::cards::CardId;
use crate::cards::faction::FactionCards;
use crate::cards::fusions::Fusion;
use crate::core::rng::GameRng;
use crate::economy::Treasury;
use crate::economy::bounty::RoundGold;
use crate::meta::profile::Profile;
use crate::rounds::battle_report::{BattleReport, Hit};
use crate::rounds::calendar::BossHistory;
use crate::rounds::embargo::{Embargo, Embargoes};
use crate::rounds::enemy_choice::{EnemyChoice, FactionReward, offer_factions};
use crate::rounds::run_effects::{RunEffect, RunEffects, Term};
use crate::rounds::traits::{PermanentTraits, WaveTrait, WaveTraits};
use crate::rounds::{RoundState, RunPhase};
use crate::units::Faction;
use crate::units::combat::Health;

pub struct SpoilsDemoPlugin;

impl Plugin for SpoilsDemoPlugin {
    fn build(&self, app: &mut App) {
        if std::env::var("JUEGO_SCREENSHOT").is_err() {
            return;
        }
        let Some(demo) = std::env::var("JUEGO_DEMO")
            .ok()
            .and_then(|name| demo(&name))
        else {
            return;
        };
        app.insert_resource(demo)
            .add_systems(Update, run_demo)
            .add_systems(
                OnEnter(RunPhase::Spoils),
                stage_offers.after(offer_factions),
            );
    }
}

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct SpoilsDemo {
    round_won: u32,
    seed: u64,
    full_board: bool,
    open: bool,
    offered: &'static [CardId],
    wide: bool,
    embargo: Option<Embargo>,
    war: Option<Faction>,
}

const DEMO: SpoilsDemo = SpoilsDemo {
    round_won: 6,
    seed: 1,
    full_board: false,
    open: false,
    offered: &[],
    wide: false,
    embargo: None,
    war: None,
};

fn demo(name: &str) -> Option<SpoilsDemo> {
    match name {
        "spoils" | "trial-scorched" | "trial-lawless" => Some(DEMO),
        "trial-lawless-elite" => Some(SpoilsDemo {
            round_won: 4,
            ..DEMO
        }),
        "spoils-fixed" => Some(SpoilsDemo {
            round_won: 4,
            embargo: Some(Embargo::ClosedGates),
            ..DEMO
        }),
        "spoils-embargo" => Some(SpoilsDemo {
            round_won: 19,
            embargo: Some(Embargo::OneOfEach),
            ..DEMO
        }),
        "spoils-drawer" => Some(SpoilsDemo {
            full_board: true,
            open: true,
            ..DEMO
        }),
        "faction-cards" => Some(SpoilsDemo {
            offered: HINTED_SET,
            ..DEMO
        }),
        "wide-spoils" => Some(SpoilsDemo {
            round_won: 56,
            wide: true,
            ..DEMO
        }),
        "war" => Some(SpoilsDemo {
            round_won: 8,
            war: Some(Faction::Yellow),
            ..DEMO
        }),
        "traits" => Some(SpoilsDemo {
            round_won: 10,
            ..DEMO
        }),
        "blindfold" => Some(DEMO),
        _ => None,
    }
}

const HINTED_SET: &[CardId] = &[CardId::Militia];

fn ripen_ingredients(board: &mut Board) {
    let lots: Vec<_> = board.lots().take(2).collect();
    for (lot, kind) in lots
        .into_iter()
        .zip([ConstructionKind::Tower, ConstructionKind::Barracks])
    {
        if let Some(options) = specialization_options(kind) {
            board.place(lot, Construction::specialized(kind, options[0]));
        }
    }
}

const DEMO_FRAME: u32 = 30;
const CASTLE_HEALTH: f32 = 0.6;
const SAVED_GOLD: u32 = 85;
const KILL_GOLD: u32 = 37;
const LEAK: f32 = 45.0;
const SHOWN_SECS: f32 = 6.0;
const FIGHTERS: [ConstructionKind; 5] = [
    ConstructionKind::Barracks,
    ConstructionKind::Archery,
    ConstructionKind::Lancery,
    ConstructionKind::Monastery,
    ConstructionKind::Tower,
];

#[allow(clippy::too_many_arguments)]
fn run_demo(
    demo: Res<SpoilsDemo>,
    mut frame: Local<u32>,
    mut round: ResMut<RoundState>,
    mut rng: ResMut<GameRng>,
    mut board: ResMut<Board>,
    mut report: ResMut<BattleReport>,
    mut gold: ResMut<RoundGold>,
    mut treasury: ResMut<Treasury>,
    mut buildings: Query<(&Building, &mut Health)>,
    mut coming: ComingDay,
    mut profile: ResMut<Profile>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    *frame += 1;
    if *frame > DEMO_FRAME {
        round.report_open = demo.open;
        round.spoils_left = SHOWN_SECS;
    }
    if *frame != DEMO_FRAME {
        return;
    }
    if demo.full_board {
        while board.expand() {}
    }
    fill_board(&mut board, &mut report);
    round.round = demo.round_won;
    round.last_leak = LEAK;
    treasury.gold = SAVED_GOLD;
    gold.from_kills = KILL_GOLD;
    *rng = GameRng::seeded(demo.seed);
    for (building, mut health) in &mut buildings {
        if building.kind == BuildingKind::Castle {
            health.current = health.max * CASTLE_HEALTH;
        }
    }
    if demo.offered == HINTED_SET {
        ripen_ingredients(&mut board);
        profile.discover(Fusion::Renegades);
    }
    if let Some(embargo) = demo.embargo {
        coming.set(embargo, demo.round_won + 1);
    }
    if let Some(faction) = demo.war {
        coming.declare_war(faction);
    }
    next.set(RunPhase::Spoils);
}

const LONG_TRAITS: [WaveTrait; 3] = [WaveTrait::Armored, WaveTrait::Vengeful, WaveTrait::Swift];

pub fn stage_offers(
    demo: Res<SpoilsDemo>,
    mut choice: ResMut<EnemyChoice>,
    mut faction_cards: ResMut<FactionCards>,
) {
    *faction_cards = FactionCards::having_offered(demo.offered);
    if !demo.wide {
        return;
    }
    for option in &mut choice.options {
        option.traits = LONG_TRAITS
            .into_iter()
            .fold(WaveTraits::NONE, WaveTraits::with);
        option.reward = FactionReward::RareCard;
    }
}

const FIRST_BOSS_ROUND: u32 = 15;
const PERMANENT: [WaveTrait; 3] = [
    WaveTrait::Vengeful,
    WaveTrait::Regenerating,
    WaveTrait::Profane,
];

#[derive(SystemParam)]
struct ComingDay<'w> {
    embargoes: ResMut<'w, Embargoes>,
    bosses: ResMut<'w, BossHistory>,
    permanent: ResMut<'w, PermanentTraits>,
    effects: ResMut<'w, RunEffects>,
}

impl ComingDay<'_> {
    fn declare_war(&mut self, faction: Faction) {
        self.effects.grant(RunEffect::War(faction), Term::Forever);
    }

    fn set(&mut self, embargo: Embargo, day: u32) {
        *self.embargoes = Embargoes::announced(embargo, day);
        if day > FIRST_BOSS_ROUND {
            self.bosses.record_fall(FIRST_BOSS_ROUND);
            for wave_trait in PERMANENT {
                self.permanent.add(wave_trait);
            }
        }
    }
}

fn fill_board(board: &mut Board, report: &mut BattleReport) {
    let lots: Vec<_> = board.lots().collect();
    for (index, lot) in lots.into_iter().enumerate() {
        let level = 1 + (index % 8) as u8;
        let kind = FIGHTERS[index % FIGHTERS.len()];
        board.place(lot, Construction::at_level(kind, level));
        report.record(
            lot,
            Hit {
                damage: 40.0 * (index as f32 + 1.5),
                killed: true,
            },
        );
        for _ in 0..index * 5 % 9 {
            report.record_kill(lot);
        }
    }
}
