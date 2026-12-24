use bevy::prelude::*;

use crate::board::reference_blow::measure_the_blow;
use crate::cards::effects::PlayerCards;
use crate::cards::powers::marks::{Mark, MarkTexts};
use crate::cards::powers::{Cast, CastField, release, remaining_after};
use crate::cards::{CardId, EffectValues};
use crate::game::GameSet;
use crate::rounds::embargo::{Embargo, TodaysEmbargo};
use crate::units::Team;
use crate::units::battle_cry::BattleCry;
use crate::units::combat::{AttackCooldown, CombatStep, resolve_attacks};
use crate::units::kills::hastened;

pub const MARKS: Option<MarkTexts> = Some([
    "Dura 15 s",
    "No Grito, sai um de graça",
    "Também dá +30% de cadência",
]);

const LONGER_CRY_SECS: f32 = 15.0;
const CRY_CADENCE: f32 = 0.3;

pub struct WarCryPlugin;

impl Plugin for WarCryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, tick_war_cry.in_set(GameSet::Economy))
            .add_systems(
                FixedUpdate,
                cry_with_the_battle
                    .in_set(GameSet::Ai)
                    .after(measure_the_blow),
            )
            .add_systems(
                FixedUpdate,
                hasten_the_rallied
                    .in_set(CombatStep::Resolve)
                    .after(resolve_attacks),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cry {
    pub remaining: f32,
    pub damage_factor: f32,
    pub speed_factor: f32,
    pub cadence: f32,
}

impl Cry {
    pub fn from_values(values: EffectValues) -> Self {
        Self {
            remaining: values.duration_secs,
            damage_factor: 1.0 + values.amount,
            speed_factor: 1.0 + values.secondary,
            cadence: 0.0,
        }
    }

    pub fn lasting(values: EffectValues) -> Self {
        Self {
            remaining: f32::INFINITY,
            ..Self::from_values(values)
        }
    }

    fn fades(&mut self, dt: f32) -> bool {
        self.remaining = remaining_after(self.remaining, dt);
        self.remaining <= 0.0
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct WarCryBuff {
    pub cast: Option<Cry>,
    pub drums: Option<Cry>,
}

impl WarCryBuff {
    fn best(&self, bonus: impl Fn(Cry) -> f32, without: f32) -> f32 {
        let cries = [self.cast, self.drums].into_iter().flatten();
        cries.map(bonus).fold(without, f32::max)
    }

    fn cadence(&self) -> f32 {
        self.best(|cry| cry.cadence, 0.0)
    }
}

pub fn damage_factor(buff: Option<&WarCryBuff>) -> f32 {
    buff.map_or(1.0, |buff| buff.best(|cry| cry.damage_factor, 1.0))
}

pub fn speed_factor(buff: Option<&WarCryBuff>) -> f32 {
    buff.map_or(1.0, |buff| buff.best(|cry| cry.speed_factor, 1.0))
}

pub fn receives_war_cry(team: Team) -> bool {
    team == Team::Player
}

fn cry_of(cast: &Cast) -> Cry {
    let cry = Cry::from_values(cast.values);
    Cry {
        remaining: if cast.reached(Mark::Fifth) {
            LONGER_CRY_SECS
        } else {
            cry.remaining
        },
        cadence: if cast.reached(Mark::Twentieth) {
            CRY_CADENCE
        } else {
            cry.cadence
        },
        ..cry
    }
}

pub fn cast(cast: &Cast, field: &mut CastField) {
    let cry = cry_of(cast);
    for (entity, team, ..) in field.units.iter() {
        if receives_war_cry(*team) {
            field
                .commands
                .entity(entity)
                .entry::<WarCryBuff>()
                .or_default()
                .and_modify(move |mut buff| buff.cast = Some(cry));
        }
    }
}

fn cry_with_the_battle(
    mut cries: MessageReader<BattleCry>,
    cards: Res<PlayerCards>,
    embargo: TodaysEmbargo,
    mut field: CastField,
) {
    if cries.read().count() == 0 || embargo.is(Embargo::Silence) {
        return;
    }
    let powers = cards.collection.powers();
    let held = powers.iter().find(|power| power.card == CardId::WarCry);
    let Some(power) = held.filter(|power| Mark::Tenth.reached(power.copies())) else {
        return;
    };
    let cast = Cast::new(
        *power,
        None,
        field.blow.damage(),
        &field.balance.cards.powers,
    );
    release(cast, &mut field);
}

fn hasten_the_rallied(time: Res<Time>, mut troops: Query<(&WarCryBuff, &mut AttackCooldown)>) {
    for (buff, mut cooldown) in &mut troops {
        let cadence = buff.cadence();
        if cadence > 0.0 && cooldown.0 > 0.0 {
            cooldown.0 = hastened(cooldown.0, cadence, time.delta_secs());
        }
    }
}

fn tick_war_cry(
    mut commands: Commands,
    time: Res<Time>,
    mut buffed: Query<(Entity, &mut WarCryBuff)>,
) {
    let dt = time.delta_secs();
    for (entity, mut buff) in &mut buffed {
        buff.cast.take_if(|cry| cry.fades(dt));
        if buff.cast.or(buff.drums).is_none() {
            commands.entity(entity).remove::<WarCryBuff>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeBoost;
    use crate::cards::powers::PowerCharges;
    use crate::cards::powers::drill::{holding, use_power};
    use crate::core::sim::Sim;
    use crate::rounds::embargo_drill::{
        impose, next_planning, planning_on, start_battle, win_battle,
    };
    use crate::units::UnitKind;
    use crate::units::battle_cry::BattleStage;

    const TILE: IVec2 = IVec2::new(4, 4);

    fn crying(copies: u32) -> (Sim, Entity) {
        let mut sim = holding(CardId::WarCry, copies);
        let troop = sim.spawn_player(UnitKind::Warrior, TILE);
        use_power(&mut sim, 0, None);
        (sim, troop)
    }

    #[test]
    fn with_five_copies_the_cry_lasts_fifteen_seconds() {
        for (copies, lasts_past_ten) in [(4, false), (5, true)] {
            let (mut sim, troop) = crying(copies);
            sim.run_secs(9.5);
            assert!(sim.has::<WarCryBuff>(troop), "{copies}");
            sim.run_secs(1.0);
            assert_eq!(sim.has::<WarCryBuff>(troop), lasts_past_ten, "{copies}");
            sim.run_secs(4.0);
            assert_eq!(sim.has::<WarCryBuff>(troop), lasts_past_ten, "{copies}");
            sim.run_secs(1.0);
            assert!(!sim.has::<WarCryBuff>(troop), "{copies}");
        }
    }

    fn ready_to_fight(copies: u32) -> Sim {
        let mut sim = planning_on(3);
        for _ in 0..copies {
            let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
            cards.collection.take_power(CardId::WarCry, 4);
        }
        sim
    }

    fn fight_until_the_cry(sim: &mut Sim) -> Entity {
        let troop = sim.hold_the_line();
        start_battle(sim);
        assert!(sim.resource::<BattleStage>().is_forming());
        assert!(!sim.has::<WarCryBuff>(troop));
        assert!(sim.run_until(12.0, |sim| !sim.resource::<BattleStage>().is_forming()));
        troop
    }

    fn uses_left(sim: &Sim) -> u32 {
        let cards = sim.resource::<PlayerCards>().collection;
        sim.resource::<PowerCharges>().remaining(&cards, 0)
    }

    #[test]
    fn with_ten_copies_one_cry_comes_out_by_itself_in_each_battle_for_free() {
        for (copies, comes_out) in [(9, false), (10, true)] {
            let mut sim = ready_to_fight(copies);
            for _ in 0..2 {
                let troop = fight_until_the_cry(&mut sim);
                assert_eq!(sim.has::<WarCryBuff>(troop), comes_out, "{copies}");
                assert_eq!(uses_left(&sim), 5);
                sim.run_secs(15.5);
                assert!(!sim.has::<WarCryBuff>(troop), "{copies}");
                win_battle(&mut sim);
                next_planning(&mut sim);
            }
        }
    }

    #[test]
    fn the_silence_keeps_the_cry_from_coming_out_by_itself() {
        let mut sim = ready_to_fight(10);
        impose(&mut sim, Embargo::Silence);
        let troop = fight_until_the_cry(&mut sim);
        sim.run_secs(1.0);
        assert!(!sim.has::<WarCryBuff>(troop));
    }

    fn recovered_in_a_second(sim: &mut Sim, unit: Entity) -> f32 {
        sim.edit::<AttackCooldown>(unit, |cooldown| cooldown.0 = 100.0);
        sim.run_secs(1.0);
        100.0 - sim.get::<AttackCooldown>(unit).0
    }

    #[track_caller]
    fn assert_near(found: f32, expected: f32) {
        assert!((found - expected).abs() < 0.03, "{found} != {expected}");
    }

    #[test]
    fn with_twenty_copies_the_troops_also_attack_faster_and_no_more_than_that() {
        for (copies, recovered) in [(19, 1.0), (20, 1.3), (40, 1.3)] {
            let (mut sim, troop) = crying(copies);
            let enemy = sim.spawn_enemy(UnitKind::Warrior, TILE + IVec2::new(20, 8));
            assert_near(recovered_in_a_second(&mut sim, troop), recovered);
            assert_near(recovered_in_a_second(&mut sim, enemy), 1.0);
            sim.run_secs(14.0);
            assert_near(recovered_in_a_second(&mut sim, troop), 1.0);
        }
    }

    #[test]
    fn under_the_war_drums_the_best_of_each_bonus_counts_and_nothing_adds_up() {
        let mut sim = holding(CardId::WarCry, 20);
        let troop = sim.spawn_player(UnitKind::Warrior, TILE);
        sim.world_mut().entity_mut(troop).insert(UpgradeBoost {
            war_drums: true,
            ..UpgradeBoost::default()
        });
        let bonuses = |sim: &Sim| {
            let buff = sim.get::<WarCryBuff>(troop);
            (damage_factor(Some(&buff)), speed_factor(Some(&buff)))
        };
        sim.step();
        sim.step();
        assert_eq!(bonuses(&sim), (1.3, 1.3));
        for _ in 0..2 {
            use_power(&mut sim, 0, None);
            sim.step();
            let (damage, speed) = bonuses(&sim);
            assert_near(damage, 2.2);
            assert_eq!(speed, 1.3);
            assert_near(recovered_in_a_second(&mut sim, troop), 1.3);
        }
        sim.run_secs(15.0);
        assert_eq!(bonuses(&sim), (1.3, 1.3));
        assert_near(recovered_in_a_second(&mut sim, troop), 1.0);
    }
}
