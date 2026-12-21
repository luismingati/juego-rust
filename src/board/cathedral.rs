use bevy::prelude::*;

use crate::board::Board;
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::RunPhase;
use crate::units::combat::{CombatStep, EffectLifetime, Health};
use crate::units::shield::Shield;
use crate::units::troops::TroopHealing;
use crate::units::{Faction, Team, Unit};
use crate::world::sprites::Sheet;

pub struct CathedralPlugin;

impl Plugin for CathedralPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CathedralPulse>()
            .add_message::<CathedralHealed>()
            .add_systems(OnEnter(RunPhase::Battle), restart_pulse)
            .add_systems(
                FixedUpdate,
                pulse_cathedral
                    .in_set(GameSet::Combat)
                    .after(CombatStep::Apply),
            );
    }
}

pub struct CathedralViewPlugin;

impl Plugin for CathedralViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show_cathedral_heals);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CathedralBalance {
    pub pulse_secs: f32,
    pub heal: f32,
}

impl Default for CathedralBalance {
    fn default() -> Self {
        Self {
            pulse_secs: 5.0,
            heal: 40.0,
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct CathedralPulse {
    elapsed: f32,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CathedralHealed {
    pub troop: Entity,
}

pub fn has_cathedral(board: &Board) -> bool {
    board.has_legendary(Fusion::Cathedral)
}

pub fn advance_pulse(elapsed: f32, dt: f32, period: f32) -> (f32, bool) {
    let next = elapsed + dt;
    if period > 0.0 && next >= period {
        (next - period, true)
    } else {
        (next, false)
    }
}

fn restart_pulse(mut pulse: ResMut<CathedralPulse>) {
    *pulse = CathedralPulse::default();
}

fn pulse_cathedral(
    time: Res<Time>,
    board: Res<Board>,
    balance: Res<Balance>,
    mut pulse: ResMut<CathedralPulse>,
    healing: Res<TroopHealing>,
    mut troops: Query<(Entity, &Team, &mut Health, &mut Shield), With<Unit>>,
    mut healed_troops: MessageWriter<CathedralHealed>,
) {
    if !has_cathedral(&board) {
        return;
    }
    let cathedral = balance.board.cathedral;
    let (elapsed, fired) = advance_pulse(pulse.elapsed, time.delta_secs(), cathedral.pulse_secs);
    pulse.elapsed = elapsed;
    if !fired {
        return;
    }
    for (troop, team, mut health, mut shield) in &mut troops {
        if *team == Team::Player && healing.reaches(*health, *shield) {
            healing.mend(&mut health, &mut shield, cathedral.heal);
            healed_troops.write(CathedralHealed { troop });
        }
    }
}

const HEAL_EFFECT_FRAME: u32 = 192;
const HEAL_EFFECT_FRAMES: usize = 11;
const HEAL_EFFECT_FPS: f32 = 14.0;
const HEAL_EFFECT_OFFSET: Vec3 = Vec3::new(0.0, 36.0, 0.02);

fn heal_effect_path(faction: Faction) -> String {
    format!(
        "tiny_swords/Units/{} Units/Monk/Heal_Effect.png",
        faction.folder()
    )
}

fn show_cathedral_heals(
    mut commands: Commands,
    mut heals: MessageReader<CathedralHealed>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    factions: Query<&Faction>,
) {
    for heal in heals.read() {
        let Ok(faction) = factions.get(heal.troop) else {
            continue;
        };
        let Ok(mut troop) = commands.get_entity(heal.troop) else {
            continue;
        };
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            &heal_effect_path(*faction),
            UVec2::splat(HEAL_EFFECT_FRAME),
            HEAL_EFFECT_FRAMES,
        );
        let lifetime = HEAL_EFFECT_FRAMES as f32 / HEAL_EFFECT_FPS;
        troop.with_child((
            Name::new("CathedralHeal"),
            sheet.sprite(0),
            sheet.animation(HEAL_EFFECT_FPS),
            Transform::from_translation(HEAL_EFFECT_OFFSET),
            EffectLifetime(Timer::from_seconds(lifetime, TimerMode::Once)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Construction, ConstructionKind, Lot};
    use crate::core::sim::Sim;
    use crate::units::UnitKind;

    fn transformed_monastery() -> Board {
        let mut board = Board::default();
        let lot = Lot::new(0, 0);
        board.place(lot, Construction::at_level(ConstructionKind::Monastery, 3));
        board.transform(lot, Fusion::Cathedral);
        board
    }

    #[test]
    fn the_pulse_fires_once_per_period_and_keeps_the_leftover() {
        assert_eq!(advance_pulse(0.0, 1.0, 5.0), (1.0, false));
        assert_eq!(advance_pulse(4.5, 1.0, 5.0), (0.5, true));
        assert_eq!(advance_pulse(4.5, 1.0, 0.0), (5.5, false));
    }

    #[test]
    fn only_a_monastery_turned_cathedral_counts() {
        assert!(!has_cathedral(&Board::default()));
        let mut plain = Board::default();
        plain.place(
            Lot::new(0, 0),
            Construction::at_level(ConstructionKind::Monastery, 3),
        );
        assert!(!has_cathedral(&plain));
        assert!(has_cathedral(&transformed_monastery()));
    }

    fn health_after_pulse(board: Board) -> f32 {
        let mut sim = Sim::with_balance(|b| {
            for kind in [UnitKind::Warrior, UnitKind::Monk] {
                b.unit_mut(kind).speed = 0.0;
            }
        });
        *sim.world_mut().resource_mut::<Board>() = board;
        let far_away = sim.spawn_player(UnitKind::Warrior, IVec2::new(34, 18));
        sim.edit::<Health>(far_away, |h| h.current = 10.0);
        let pulse = sim.resource::<Balance>().board.cathedral.pulse_secs;
        sim.run_secs(pulse + 0.5);
        sim.get::<Health>(far_away).current
    }

    #[test]
    fn the_cathedral_heals_wounded_troops_far_from_the_monastery() {
        let heal = Balance::default().board.cathedral.heal;
        assert_eq!(health_after_pulse(Board::default()), 10.0);
        assert_eq!(health_after_pulse(transformed_monastery()), 10.0 + heal);
    }

    fn shield_after_pulse(decrees: &[crate::cards::decrees::Decree]) -> f32 {
        let mut sim = Sim::with_balance(|b| b.unit_mut(UnitKind::Warrior).speed = 0.0);
        *sim.world_mut().resource_mut::<Board>() = transformed_monastery();
        sim.world_mut()
            .insert_resource(crate::cards::decrees::Decrees::with(decrees));
        let full = sim.spawn_player(UnitKind::Warrior, IVec2::new(34, 18));
        let pulse = sim.resource::<Balance>().board.cathedral.pulse_secs;
        sim.run_secs(pulse + 0.5);
        sim.get::<crate::units::shield::Shield>(full).amount
    }

    #[test]
    fn with_the_aegis_the_cathedral_pulse_shields_the_full_troops() {
        let heal = Balance::default().board.cathedral.heal;
        assert_eq!(shield_after_pulse(&[]), 0.0);
        assert_eq!(
            shield_after_pulse(&[crate::cards::decrees::Decree::Aegis]),
            heal
        );
    }
}
