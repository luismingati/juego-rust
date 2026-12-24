use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::window::PrimaryWindow;

use crate::board::influence::UpgradeKind;
use crate::board::levels::Specialization;
use crate::board::refinements::level_up;
use crate::board::{Board, Construction, ConstructionKind, Lot, lot_at};
use crate::buildings::{BuildingKind, spawn_building};
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::core::grid::Grid;
use crate::core::rng::GameRng;
use crate::meta::codex_view::TappedPage;
use crate::meta::council::{ChooseCouncilTab, CouncilTab, SkipCouncilAtStart};
use crate::meta::feats::{Feats, RunFeats};
use crate::meta::lineage::Lineage;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::{Omen, OmenStart};
use crate::meta::profile::Profile;
use crate::meta::relics::RelicId;
use crate::rounds::bosses::Boss;
use crate::rounds::calendar::{BossHistory, calendar};
use crate::rounds::embargo::{Embargo, Embargoes};
use crate::rounds::reinforcements::Summoner;
use crate::rounds::run_stats::{RunStats, TopDamage};
use crate::rounds::traits::{PermanentTraits, WaveTrait, WaveTraits};
use crate::rounds::waves::{EnemySpec, WaveBalance, WavePlan, plan_wave};
use crate::rounds::{
    PauseState, RoundState, RunPhase, StartBattle, WaveSchedule, spawn_wave_enemies,
};
use crate::ui::pointer::cursor_world;
use crate::units::battle_cry::HoldBattleCry;
use crate::units::combat::Health;
use crate::units::{Faction, Team, Unit, UnitKind, spawn_unit};
use crate::world::camera::MainCamera;
use crate::world::map::{TILE, tile_to_world};

mod boss_preview;
mod exhaustion;
mod horde;
mod trials;

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (spawn_squad_at_cursor, build_at_cursor));
        let Ok(path) = std::env::var("JUEGO_SCREENSHOT") else {
            return;
        };
        let demo_name = std::env::var("JUEGO_DEMO").ok();
        let demo = match std::env::var("JUEGO_DEMO").as_deref() {
            Ok("combat") => Some(Demo::Combat),
            Ok("units") => Some(Demo::Units),
            Ok("tower") => Some(Demo::Tower),
            Ok("wave") => Some(Demo::Wave),
            Ok("trial-weight") => Some(Demo::Battle),
            Ok("mastery-unlock") => Some(Demo::End(VICTORY_DEMO)),
            Ok("battle") => Some(Demo::Battle),
            Ok("turncoats") => Some(Demo::Turncoats),
            Ok("charge") => Some(Demo::Charge),
            Ok("omen-hud") => Some(Demo::OmenHud),
            Ok("shield") => Some(Demo::Shield),
            Ok("exhaustion") => Some(Demo::Exhaustion),
            Ok("victory") => Some(Demo::End(VICTORY_DEMO)),
            Ok("defeat") => Some(Demo::End(DEFEAT_DEMO)),
            Ok("conqueror") => Some(Demo::Boss(Boss::Conqueror)),
            Ok("guardian") => Some(Demo::Boss(Boss::Guardian)),
            Ok("huntress") => Some(Demo::Boss(Boss::Huntress)),
            Ok("prophet") => Some(Demo::Boss(Boss::Prophet)),
            Ok("boss-notice") => Some(Demo::BossNotice),
            Ok("pause") => Some(Demo::Pause),
            Ok("chain") => Some(Demo::Chain),
            Ok("council" | "council-kingdom" | "council-trials" | "council-trials-locked") => {
                Some(Demo::Council)
            }
            Ok("chronicles") => Some(Demo::Chronicles),
            Ok("codex") => Some(Demo::Codex),
            Ok("tribute") => Some(Demo::End(DEFEAT_DEMO)),
            Ok("reign-end" | "feats") => Some(Demo::End(REIGN_END_DEMO)),
            Ok("rematch") => Some(Demo::Rematch),
            Ok("crowded-rematch") => Some(Demo::CrowdedRematch),
            Ok("crowded-notice") => Some(Demo::CrowdedNotice),
            Ok("embargo") => Some(Demo::Embargo),
            Ok("embargo-notice") => Some(Demo::EmbargoNotice),
            Ok("reign-pause") => Some(Demo::ReignPause),
            Ok("horde") => Some(Demo::Horde),
            Ok("empowered") => Some(Demo::Empowered),
            _ => None,
        };
        if std::env::var("JUEGO_DEMO").as_deref() == Ok("tribute") {
            app.insert_resource(tribute_demo_profile());
        }
        if std::env::var("JUEGO_DEMO").as_deref() == Ok("feats") {
            app.insert_resource(chronicles_demo_profile());
        }
        if demo == Some(Demo::Council) {
            app.insert_resource(council_demo_profile());
        } else if demo == Some(Demo::Chronicles) {
            app.insert_resource(chronicles_demo_profile());
        } else if demo == Some(Demo::Codex) {
            app.insert_resource(codex_demo_profile());
        } else {
            app.insert_resource(SkipCouncilAtStart);
            app.insert_resource(omen_start_of(demo_name.as_deref()));
        }
        trials::prepare_trial_demo(app);
        let capture_frame = std::env::var("JUEGO_CAPTURE_FRAME")
            .ok()
            .and_then(|f| f.parse().ok())
            .unwrap_or(match demo {
                Some(Demo::Wave) => WAVE_CAPTURE_FRAME,
                Some(
                    Demo::Battle
                    | Demo::OmenHud
                    | Demo::Turncoats
                    | Demo::Embargo
                    | Demo::Charge
                    | Demo::Shield
                    | Demo::Exhaustion
                    | Demo::Horde,
                ) => u32::MAX - horde::HORDE_EXIT_DELAY,
                Some(Demo::Chain) => CHAIN_CAPTURE_FRAME,
                Some(Demo::Boss(Boss::Huntress)) => HUNTRESS_CAPTURE_FRAME,
                _ => DEFAULT_CAPTURE_FRAME,
            });
        let zoom = std::env::var("JUEGO_ZOOM")
            .ok()
            .and_then(|z| z.parse().ok());
        if demo == Some(Demo::Horde) {
            app.add_plugins(horde::HordeDemoPlugin);
        }
        if std::env::var("JUEGO_OFFSCREEN").is_ok() {
            app.add_systems(PostStartup, render_offscreen);
        }
        app.insert_resource(ScreenshotPlan {
            path,
            demo,
            zoom,
            capture_frame,
            exit_delay: match demo {
                Some(Demo::Horde) => horde::HORDE_EXIT_DELAY,
                _ => EXIT_DELAY,
            },
            frame: 0,
        })
        .add_systems(
            Update,
            (
                run_screenshot_plan,
                (
                    run_tower_demo,
                    run_wave_demo,
                    boss_preview::run_boss_preview_demo,
                    run_empowered_demo,
                    (run_end_demo, trials::run_mastery_unlock_demo).chain(),
                    trials::run_trial_cards_demo,
                    trials::run_council_demo,
                    run_boss_demo,
                    run_battle_demo,
                    time_battle_capture,
                    exhaustion::run_exhaustion_demo,
                    run_chain_demo,
                    (run_chronicles_demo, run_codex_demo),
                ),
            )
                .chain(),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Demo {
    OmenHud,
    Combat,
    Units,
    Tower,
    Wave,
    Battle,
    Turncoats,
    End(EndDemo),
    Boss(Boss),
    BossNotice,
    Rematch,
    CrowdedRematch,
    CrowdedNotice,
    EmbargoNotice,
    Embargo,
    Pause,
    ReignPause,
    Chain,
    Council,
    Chronicles,
    Codex,
    Charge,
    Shield,
    Exhaustion,
    Horde,
    Empowered,
}

#[derive(Clone, Copy, PartialEq)]
struct EndDemo {
    phase: RunPhase,
    round: u32,
    boss_fall: Option<u32>,
}

const VICTORY_DEMO: EndDemo = EndDemo {
    phase: RunPhase::Victory,
    round: 15,
    boss_fall: Some(15),
};
const DEFEAT_DEMO: EndDemo = EndDemo {
    phase: RunPhase::Defeat,
    round: 9,
    boss_fall: None,
};
const REIGN_END_DEMO: EndDemo = EndDemo {
    phase: RunPhase::Defeat,
    round: 23,
    boss_fall: Some(15),
};

const OMEN_HUD_TRAITS: [WaveTrait; 3] = [WaveTrait::Vengeful, WaveTrait::Swift, WaveTrait::Profane];
const OMEN_DEMO: [Omen; 3] = [Omen::GoldRush, Omen::Storm, Omen::Tide];

fn omen_start_of(demo: Option<&str>) -> OmenStart {
    match demo {
        Some("omen") => OmenStart::Offered(OMEN_DEMO.to_vec()),
        Some("omen-hud") => OmenStart::Given(Omen::Tide),
        Some("blindfold") => OmenStart::Given(Omen::Blindfold),
        Some("seven-cards") => OmenStart::Given(Omen::NoReturn),
        _ => OmenStart::Declined,
    }
}

fn council_demo_profile() -> Profile {
    Profile {
        runs_played: 12,
        victories: 3,
        best_round: 15,
        relics: vec![
            RelicId::OldVault,
            RelicId::Mill,
            RelicId::ScoutMap,
            RelicId::RoyalSeal,
            RelicId::MiserPact,
            RelicId::WarHorn,
        ],
        equipped_relics: vec![RelicId::Mill, RelicId::WarHorn],
        best_crest_won: Some(2),
        last_crest: 2,
        last_lineage: Lineage::Bow,
        ..Profile::default()
    }
}

fn chronicles_demo_profile() -> Profile {
    Profile {
        discovered_fusions: vec![Fusion::EternalRain, Fusion::MartyrLegion, Fusion::Cathedral],
        feats: Feats::new(870, 12, 240),
        ..council_demo_profile()
    }
}

fn codex_demo_profile() -> Profile {
    Profile {
        discovered_fusions: Fusion::ALL
            .into_iter()
            .filter(|fusion| !CODEX_DEMO_HIDDEN.contains(fusion))
            .collect(),
        ..chronicles_demo_profile()
    }
}

fn run_codex_demo(plan: Res<ScreenshotPlan>, mut tapped: ResMut<TappedPage>) {
    if plan.demo == Some(Demo::Codex) && plan.frame == COMBAT_DEMO_FRAME {
        tapped.0 = Some(Fusion::Inferno);
    }
}

fn run_chronicles_demo(plan: Res<ScreenshotPlan>, mut choose: MessageWriter<ChooseCouncilTab>) {
    let shown = matches!(plan.demo, Some(Demo::Chronicles | Demo::Codex));
    if shown && plan.frame == COMBAT_DEMO_FRAME {
        choose.write(ChooseCouncilTab(CouncilTab::Chronicles));
    }
}

fn tribute_demo_profile() -> Profile {
    Profile {
        runs_played: 4,
        best_round: 8,
        relics: vec![RelicId::Mill],
        ..Profile::default()
    }
}

const CODEX_DEMO_HIDDEN: [Fusion; 4] = [
    Fusion::IronFortress,
    Fusion::Bastille,
    Fusion::Citadel,
    Fusion::StormEye,
];
const SQUAD_KEYS: [(KeyCode, UnitKind); 4] = [
    (KeyCode::F1, UnitKind::Warrior),
    (KeyCode::F2, UnitKind::Lancer),
    (KeyCode::F3, UnitKind::Archer),
    (KeyCode::F4, UnitKind::Monk),
];
const BUILD_KEYS: [(KeyCode, ConstructionKind); 5] = [
    (KeyCode::F7, ConstructionKind::Barracks),
    (KeyCode::F8, ConstructionKind::Archery),
    (KeyCode::F9, ConstructionKind::Lancery),
    (KeyCode::F10, ConstructionKind::Monastery),
    (KeyCode::F11, ConstructionKind::Tower),
];
const UNITS_DEMO_ENEMY_TILE: (f32, f32) = (24.5, 9.5);
const UNITS_DEMO_ALLY_TILE: (f32, f32) = (21.0, 8.5);
const UNITS_DEMO_ENEMIES: [(UnitKind, Vec2); 6] = [
    (UnitKind::Lancer, Vec2::new(0.0, 0.0)),
    (UnitKind::Lancer, Vec2::new(0.0, -TILE)),
    (UnitKind::Warrior, Vec2::new(0.0, TILE)),
    (UnitKind::Archer, Vec2::new(TILE * 1.5, TILE * 0.5)),
    (UnitKind::Archer, Vec2::new(TILE * 1.5, -TILE * 0.5)),
    (UnitKind::Monk, Vec2::new(TILE * 2.5, 0.0)),
];
const UNITS_DEMO_ALLIES: [(UnitKind, Vec2); 4] = [
    (UnitKind::Lancer, Vec2::new(0.0, -TILE * 1.5)),
    (UnitKind::Archer, Vec2::new(-TILE * 1.5, 0.0)),
    (UnitKind::Archer, Vec2::new(-TILE * 1.5, -TILE)),
    (UnitKind::Monk, Vec2::new(-TILE * 2.0, TILE * 0.5)),
];
const DEBUG_SQUAD: [Vec2; 3] = [
    Vec2::new(0.0, 0.0),
    Vec2::new(0.0, TILE),
    Vec2::new(TILE * 0.8, TILE * 0.5),
];
const COMBAT_DEMO_TILE: (f32, f32) = (23.5, 9.0);
const DEMO_TOWER_TILE: IVec2 = IVec2::new(22, 8);
const DEMO_TOWER_ENEMIES: (f32, f32) = (27.5, 9.5);
const WAVE_CAPTURE_FRAME: u32 = 420;
const HUNTRESS_CAPTURE_FRAME: u32 = 70;
const BATTLE_CAPTURE_SECS: f32 = 11.0;
const CHARGE_CAPTURE_SECS: f32 = 7.0;
const SHIELD_CAPTURE_SECS: f32 = 10.0;
const BATTLE_DEMO_ROUND: u32 = 4;
const EMPOWERED_DEMO_ROUND: u32 = 38;
const BATTLE_DEMO_BOARD: [(Lot, ConstructionKind, u8); 6] = [
    (Lot::new(1, 1), ConstructionKind::Barracks, 2),
    (Lot::new(1, 2), ConstructionKind::Lancery, 1),
    (Lot::new(0, 1), ConstructionKind::Archery, 2),
    (Lot::new(0, 2), ConstructionKind::Monastery, 1),
    (Lot::new(2, 0), ConstructionKind::Tower, 1),
    (Lot::new(1, 0), ConstructionKind::Barracks, 1),
];
const TURNCOATS_DEMO_DECREES: [Decree; 10] = [Decree::Turncoat; 10];
const TURNCOATS_CAPTURE_SECS: f32 = 12.0;
const TURNCOATS_DEMO_ROUND: u32 = 8;
const SHIELD_DEMO_BOARD: [(Lot, ConstructionKind, u8); 5] = [
    (Lot::new(1, 1), ConstructionKind::Barracks, 2),
    (Lot::new(1, 2), ConstructionKind::Lancery, 2),
    (Lot::new(0, 1), ConstructionKind::Archery, 2),
    (Lot::new(0, 2), ConstructionKind::Monastery, 2),
    (Lot::new(2, 0), ConstructionKind::Monastery, 1),
];
const SHIELD_DEMO_UPGRADES: [(Lot, UpgradeKind); 3] = [
    (Lot::new(0, 0), UpgradeKind::Altar),
    (Lot::new(2, 1), UpgradeKind::Altar),
    (Lot::new(1, 0), UpgradeKind::Sanctuary),
];
const SHIELD_DEMO_DECREES: [Decree; 2] = [Decree::Aegis, Decree::Retribution];
const OFFSCREEN_SIZE: UVec2 = UVec2::new(1280, 720);
const END_DEMO_CREST: u32 = 2;
const END_DEMO_OMEN: Omen = Omen::Blindfold;
const END_DEMO_STATS: RunStats = RunStats {
    enemies_killed: 312,
    gold_earned: 1874,
    highest_level: 3,
    top_damage: Some(TopDamage {
        construction: Construction::at_level(ConstructionKind::Archery, 3),
        damage: 4820.0,
    }),
    play_secs: 1694.0,
};
const END_DEMO_FEATS: Feats = Feats::new(640, 17, 212);
const END_DEMO_DECREES: [Decree; 4] = [
    Decree::ExplosiveDeath,
    Decree::ExplosiveDeath,
    Decree::Fury,
    Decree::WarSpoils,
];
const BOSS_DEMO_ESCORT: [UnitKind; 5] = [
    UnitKind::Warrior,
    UnitKind::Warrior,
    UnitKind::Lancer,
    UnitKind::Archer,
    UnitKind::Archer,
];
const BOSS_DEMO_SHIFT: Vec2 = Vec2::new(-13.0 * TILE, 0.0);
const BOSS_DEMO_TROOPS_TILE: (f32, f32) = (20.0, 10.0);
const BOSS_DEMO_REAR_OFFSET: Vec2 = Vec2::new(-2.5 * TILE, 0.0);
const PROPHET_DEMO_CALL: Summoner = Summoner {
    until_next: 0.5,
    calls_left: 1,
};

fn spawn_squad(commands: &mut Commands, kind: UnitKind, team: Team, center: Vec2) {
    let faction = match team {
        Team::Player => Faction::Blue,
        Team::Enemy => Faction::Red,
    };
    for offset in DEBUG_SQUAD {
        spawn_unit(commands, kind, team, faction, center + offset);
    }
}

fn spawn_mixed(
    commands: &mut Commands,
    team: Team,
    faction: Faction,
    center: Vec2,
    units: &[(UnitKind, Vec2)],
) {
    for (kind, offset) in units {
        spawn_unit(commands, *kind, team, faction, center + *offset);
    }
}

fn spawn_squad_at_cursor(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
) {
    let Some(kind) = SQUAD_KEYS
        .iter()
        .find(|(key, _)| keys.just_pressed(*key))
        .map(|(_, kind)| *kind)
    else {
        return;
    };
    let team = if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        Team::Player
    } else {
        Team::Enemy
    };
    let (camera, camera_transform) = *camera;
    if let Some(center) = cursor_world(&window, camera, camera_transform) {
        spawn_squad(&mut commands, kind, team, center);
    }
}

fn build_at_cursor(
    keys: Res<ButtonInput<KeyCode>>,
    mut board: ResMut<Board>,
    mut rng: ResMut<GameRng>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
) {
    let Some(kind) = BUILD_KEYS
        .iter()
        .find(|(key, _)| keys.just_pressed(*key))
        .map(|(_, kind)| *kind)
    else {
        return;
    };
    let (camera, camera_transform) = *camera;
    let Some(cursor) = cursor_world(&window, camera, camera_transform) else {
        return;
    };
    let Some(lot) = lot_at(board.size(), cursor) else {
        return;
    };
    let built = level_up(board.construction(lot), kind, &mut rng);
    board.place(lot, built);
}

const CHAIN_DEMO_BOARD: [(Lot, ConstructionKind, u8); 5] = [
    (Lot::new(1, 1), ConstructionKind::Barracks, 3),
    (Lot::new(1, 2), ConstructionKind::Barracks, 2),
    (Lot::new(1, 0), ConstructionKind::Lancery, 2),
    (Lot::new(0, 1), ConstructionKind::Archery, 2),
    (Lot::new(0, 2), ConstructionKind::Monastery, 2),
];
const CHAIN_DEMO_DECREES: [Decree; 7] = [
    Decree::ExplosiveDeath,
    Decree::ExplosiveDeath,
    Decree::BloodPact,
    Decree::Fury,
    Decree::Vanguard,
    Decree::Martyrs,
    Decree::Recruitment,
];
const CHAIN_DEMO_ROUND: u32 = 6;
const CHAIN_FIRST_BLAST_FRAME: u32 = 150;
const CHAIN_BLAST_EVERY: u32 = 7;
const CHAIN_BLASTS: u32 = 8;
const CHAIN_CAPTURE_FRAME: u32 = CHAIN_FIRST_BLAST_FRAME + CHAIN_BLAST_EVERY * CHAIN_BLASTS;

fn demo_wave(round: u32, waves: &WaveBalance, rng: &mut GameRng) -> WavePlan {
    let mut bosses = BossHistory::default();
    bosses.announce(round, waves, rng);
    plan_wave(calendar(round, &bosses, waves), waves, rng)
}

fn run_chain_demo(
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut rng: ResMut<GameRng>,
    mut start_battle: MessageWriter<StartBattle>,
    mut troops: Query<(&Team, &Transform, &mut Health), With<Unit>>,
) {
    if plan.demo != Some(Demo::Chain) {
        return;
    }
    if plan.frame == COMBAT_DEMO_FRAME {
        for (lot, kind, level) in CHAIN_DEMO_BOARD {
            board.place(lot, Construction::at_level(kind, level));
        }
        board.place(
            Lot::new(1, 1),
            Construction::specialized(ConstructionKind::Barracks, Specialization::Berserkers),
        );
        *decrees = Decrees::with(&CHAIN_DEMO_DECREES);
        round.round = CHAIN_DEMO_ROUND;
        schedule.plan = Some(demo_wave(CHAIN_DEMO_ROUND, &balance.waves, &mut rng));
        start_battle.write(StartBattle);
    }
    let since = plan.frame.saturating_sub(CHAIN_FIRST_BLAST_FRAME);
    if plan.frame < CHAIN_FIRST_BLAST_FRAME
        || !since.is_multiple_of(CHAIN_BLAST_EVERY)
        || since / CHAIN_BLAST_EVERY >= CHAIN_BLASTS
    {
        return;
    }
    let frontmost = troops
        .iter_mut()
        .filter(|(team, _, health)| **team == Team::Player && !health.is_dead())
        .max_by(|a, b| a.1.translation.x.total_cmp(&b.1.translation.x));
    if let Some((_, _, mut health)) = frontmost {
        health.current = 0.0;
    }
}

fn time_battle_capture(
    time: Res<Time<Virtual>>,
    phase: Res<State<RunPhase>>,
    mut plan: ResMut<ScreenshotPlan>,
    mut battle_began: Local<Option<f32>>,
) {
    let wait = match plan.demo {
        Some(Demo::Battle | Demo::OmenHud | Demo::Embargo) => BATTLE_CAPTURE_SECS,
        Some(Demo::Turncoats) => TURNCOATS_CAPTURE_SECS,
        Some(Demo::Charge) => CHARGE_CAPTURE_SECS,
        Some(Demo::Shield) => SHIELD_CAPTURE_SECS,
        Some(Demo::Horde) => horde::HORDE_CAPTURE_SECS,
        _ => return,
    };
    let fighting = *phase.get() == RunPhase::Battle;
    let cut_short = !fighting && battle_began.is_some() && plan.demo == Some(Demo::Horde);
    if !fighting && !cut_short {
        return;
    }
    let began = *battle_began.get_or_insert(time.elapsed_secs());
    let due = cut_short || time.elapsed_secs() - began >= wait;
    if due && plan.capture_frame > plan.frame {
        plan.capture_frame = plan.frame + 1;
    }
}

fn run_battle_demo(
    mut commands: Commands,
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut rng: ResMut<GameRng>,
    mut start_battle: MessageWriter<StartBattle>,
    mut loadout: ResMut<RunLoadout>,
    mut permanent: ResMut<PermanentTraits>,
) {
    let battle = matches!(
        plan.demo,
        Some(
            Demo::Battle
                | Demo::OmenHud
                | Demo::Turncoats
                | Demo::Embargo
                | Demo::Charge
                | Demo::Shield
                | Demo::Exhaustion
        )
    );
    if !battle || plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    if plan.demo == Some(Demo::Charge) {
        commands.insert_resource(HoldBattleCry);
    }
    if plan.demo == Some(Demo::OmenHud) {
        loadout.crest = END_DEMO_CREST;
        for wave_trait in OMEN_HUD_TRAITS {
            permanent.add(wave_trait);
        }
    }
    if plan.demo == Some(Demo::Turncoats) {
        *decrees = Decrees::with(&TURNCOATS_DEMO_DECREES);
    }
    if plan.demo == Some(Demo::Embargo) {
        let closed = Embargoes::announced(Embargo::ClosedFlank, BATTLE_DEMO_ROUND);
        commands.insert_resource(closed);
    }
    if plan.demo == Some(Demo::Shield) {
        for (lot, kind, level) in SHIELD_DEMO_BOARD {
            board.place(lot, Construction::at_level(kind, level));
        }
        for (lot, upgrade) in SHIELD_DEMO_UPGRADES {
            board.place_upgrade(lot, upgrade);
        }
        *decrees = Decrees::with(&SHIELD_DEMO_DECREES);
    } else {
        for (lot, kind, level) in BATTLE_DEMO_BOARD {
            board.place(lot, Construction::at_level(kind, level));
        }
    }
    round.round = match plan.demo {
        Some(Demo::Turncoats) => TURNCOATS_DEMO_ROUND,
        _ => BATTLE_DEMO_ROUND,
    };
    schedule.plan = Some(demo_wave(round.round, &balance.waves, &mut rng));
    start_battle.write(StartBattle);
}

#[derive(Resource)]
struct ScreenshotPlan {
    path: String,
    demo: Option<Demo>,
    capture_frame: u32,
    exit_delay: u32,
    zoom: Option<f32>,
    frame: u32,
}

const COMBAT_DEMO_FRAME: u32 = 30;
const DEFAULT_CAPTURE_FRAME: u32 = 240;
const EXIT_DELAY: u32 = 60;

fn run_tower_demo(
    mut commands: Commands,
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    mut grid: ResMut<Grid>,
) {
    if plan.demo != Some(Demo::Tower) || plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    spawn_building(
        &mut commands,
        &mut grid,
        &balance,
        BuildingKind::Tower,
        DEMO_TOWER_TILE,
    );
    let enemies = tile_to_world(DEMO_TOWER_ENEMIES.0, DEMO_TOWER_ENEMIES.1);
    spawn_squad(&mut commands, UnitKind::Warrior, Team::Enemy, enemies);
}

fn run_empowered_demo(
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut rng: ResMut<GameRng>,
) {
    if plan.demo != Some(Demo::Empowered) || plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    round.round = EMPOWERED_DEMO_ROUND;
    schedule.plan = Some(demo_wave(EMPOWERED_DEMO_ROUND, &balance.waves, &mut rng));
}

fn run_wave_demo(
    plan: Res<ScreenshotPlan>,
    mut start_battle: MessageWriter<StartBattle>,
    mut bosses: ResMut<BossHistory>,
    mut pause: ResMut<NextState<PauseState>>,
) {
    if plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    match plan.demo {
        Some(Demo::Wave) => {
            start_battle.write(StartBattle);
        }
        Some(Demo::Pause) => pause.set(PauseState::Paused),
        Some(Demo::ReignPause) => {
            bosses.record_fall(VICTORY_DEMO.round);
            pause.set(PauseState::Paused);
        }
        _ => {}
    }
}

fn run_end_demo(
    plan: Res<ScreenshotPlan>,
    mut bosses: ResMut<BossHistory>,
    mut stats: ResMut<RunStats>,
    mut feats: ResMut<RunFeats>,
    mut decrees: ResMut<Decrees>,
    mut round: ResMut<RoundState>,
    mut loadout: ResMut<RunLoadout>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    let Some(Demo::End(end)) = plan.demo else {
        return;
    };
    if plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    *stats = END_DEMO_STATS;
    feats.0 = END_DEMO_FEATS;
    *decrees = Decrees::with(&END_DEMO_DECREES);
    loadout.crest = END_DEMO_CREST;
    loadout.omen = Some(END_DEMO_OMEN);
    if let Some(fall) = end.boss_fall {
        bosses.record_fall(fall);
    }
    round.round = end.round;
    round.survived = match end.phase {
        RunPhase::Defeat => end.round - 1,
        _ => end.round,
    };
    next.set(end.phase);
}

fn run_boss_demo(
    mut commands: Commands,
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    grid: Res<Grid>,
) {
    let Some(Demo::Boss(boss)) = plan.demo else {
        return;
    };
    if plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    let lead = std::iter::once(EnemySpec::boss(boss));
    let escort = BOSS_DEMO_ESCORT.into_iter().map(EnemySpec::elite);
    let units: Vec<EnemySpec> = lead.chain(escort).collect();
    let troops = tile_to_world(BOSS_DEMO_TROOPS_TILE.0, BOSS_DEMO_TROOPS_TILE.1);
    spawn_squad(&mut commands, UnitKind::Warrior, Team::Player, troops);
    if boss == Boss::Huntress {
        let rear = troops + BOSS_DEMO_REAR_OFFSET;
        spawn_squad(&mut commands, UnitKind::Archer, Team::Player, rear);
    }
    let round = balance.waves.boss_round;
    let spawned = spawn_wave_enemies(
        &mut commands,
        &grid,
        &balance,
        Faction::Black,
        WaveTraits::NONE,
        round,
        &units,
    );
    if boss == Boss::Prophet
        && let Some((prophet, _)) = spawned.enemies.first()
    {
        commands.entity(*prophet).insert(PROPHET_DEMO_CALL);
    }
    for (enemy, pos) in spawned.enemies {
        commands.entity(enemy).insert(Transform::from_translation(
            (pos + BOSS_DEMO_SHIFT).extend(0.0),
        ));
    }
}

fn run_screenshot_plan(
    mut commands: Commands,
    mut plan: ResMut<ScreenshotPlan>,
    mut projection: Single<&mut Projection, With<MainCamera>>,
    mut exit: MessageWriter<AppExit>,
    offscreen: Option<Res<OffscreenTarget>>,
) {
    plan.frame += 1;
    if let (1, Some(zoom), Projection::Orthographic(ortho)) =
        (plan.frame, plan.zoom, projection.as_mut())
    {
        ortho.scale = zoom;
    }
    match plan.frame {
        COMBAT_DEMO_FRAME if plan.demo == Some(Demo::Combat) => {
            let center = tile_to_world(COMBAT_DEMO_TILE.0, COMBAT_DEMO_TILE.1);
            spawn_squad(&mut commands, UnitKind::Warrior, Team::Enemy, center);
        }
        COMBAT_DEMO_FRAME if plan.demo == Some(Demo::Units) => {
            let enemies = tile_to_world(UNITS_DEMO_ENEMY_TILE.0, UNITS_DEMO_ENEMY_TILE.1);
            let allies = tile_to_world(UNITS_DEMO_ALLY_TILE.0, UNITS_DEMO_ALLY_TILE.1);
            spawn_mixed(
                &mut commands,
                Team::Enemy,
                Faction::Purple,
                enemies,
                &UNITS_DEMO_ENEMIES,
            );
            spawn_mixed(
                &mut commands,
                Team::Player,
                Faction::Blue,
                allies,
                &UNITS_DEMO_ALLIES,
            );
        }
        frame if frame == plan.capture_frame => {
            let shot = match offscreen {
                Some(target) => Screenshot::image(target.0.clone()),
                None => Screenshot::primary_window(),
            };
            commands
                .spawn(shot)
                .observe(save_to_disk(plan.path.clone()))
                .observe(exit_after_capture);
        }
        frame if frame == plan.capture_frame + plan.exit_delay => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn exit_after_capture(_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>) {
    exit.write(AppExit::Success);
}

#[derive(Resource)]
struct OffscreenTarget(Handle<Image>);

fn render_offscreen(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<MainCamera>>,
) {
    let mut image = Image::new_target_texture(
        OFFSCREEN_SIZE.x,
        OFFSCREEN_SIZE.y,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = images.add(image);
    commands.entity(*camera).insert((
        RenderTarget::Image(ImageRenderTarget::from(handle.clone())),
        IsDefaultUiCamera,
    ));
    commands.insert_resource(OffscreenTarget(handle));
}
