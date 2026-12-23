use bevy::prelude::*;

use crate::economy::bounty::RoundGold;
use crate::game::GameSet;
use crate::rounds::{RunPhase, SpoilsStep};
use crate::units::Team;
use crate::units::chains::KillChains;
use crate::units::damage::{DamageDealt, DamageOrigin};
use crate::units::kills::credit_kills;

pub struct FeatsPlugin;

impl Plugin for FeatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunFeats>()
            .add_systems(
                FixedUpdate,
                (note_strongest_hit, note_longest_chain.after(credit_kills))
                    .in_set(GameSet::Cleanup)
                    .run_if(in_state(RunPhase::Battle)),
            )
            .add_systems(
                OnEnter(RunPhase::Spoils),
                note_richest_spoils.in_set(SpoilsStep::Growth),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Feat {
    StrongestHit,
    LongestChain,
    RichestSpoils,
}

impl Feat {
    pub const COUNT: usize = 3;
    pub const ALL: [Feat; Self::COUNT] =
        [Self::StrongestHit, Self::LongestChain, Self::RichestSpoils];

    pub fn key(self) -> &'static str {
        match self {
            Self::StrongestHit => "strongest_hit",
            Self::LongestChain => "longest_chain",
            Self::RichestSpoils => "richest_spoils",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::StrongestHit => "Maior golpe",
            Self::LongestChain => "Maior cadeia",
            Self::RichestSpoils => "Mais ouro num Espólio",
        }
    }

    pub fn amount(self, value: u32) -> String {
        match (self, value) {
            (_, 0) => "nenhum".to_string(),
            (Self::StrongestHit, damage) => format!("{damage} de dano"),
            (Self::LongestChain, 1) => "1 abate".to_string(),
            (Self::LongestChain, kills) => format!("{kills} abates"),
            (Self::RichestSpoils, gold) => format!("{gold} de ouro"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Feats {
    values: [u32; Feat::COUNT],
}

impl Feats {
    pub const fn new(strongest_hit: u32, longest_chain: u32, richest_spoils: u32) -> Self {
        Self {
            values: [strongest_hit, longest_chain, richest_spoils],
        }
    }

    pub fn value(&self, feat: Feat) -> u32 {
        self.values[feat as usize]
    }

    pub fn value_mut(&mut self, feat: Feat) -> &mut u32 {
        &mut self.values[feat as usize]
    }

    pub fn raise(&mut self, feat: Feat, reached: u32) {
        let value = self.value_mut(feat);
        *value = reached.max(*value);
    }

    pub fn outdo(&mut self, run: Feats) {
        for feat in Feat::ALL {
            self.raise(feat, run.value(feat));
        }
    }

    pub fn beats(&self, best: &Feats, feat: Feat) -> bool {
        self.value(feat) > best.value(feat)
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunFeats(pub Feats);

impl RunFeats {
    fn raise(run: &mut ResMut<Self>, feat: Feat, reached: u32) {
        if reached > run.0.value(feat) {
            run.0.raise(feat, reached);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatLine {
    pub name: &'static str,
    pub amount: String,
    pub beaten: bool,
}

pub fn feat_lines(run: &Feats, best: &Feats) -> [FeatLine; Feat::COUNT] {
    Feat::ALL.map(|feat| FeatLine {
        name: feat.name(),
        amount: feat.amount(run.value(feat)),
        beaten: run.beats(best, feat),
    })
}

pub fn counts_as_hit(dealt: DamageDealt) -> bool {
    dealt.team == Some(Team::Enemy)
        && matches!(
            dealt.origin,
            DamageOrigin::Troop | DamageOrigin::Tower | DamageOrigin::Keep | DamageOrigin::Power
        )
}

fn note_strongest_hit(mut dealt: MessageReader<DamageDealt>, mut run: ResMut<RunFeats>) {
    let strongest = dealt
        .read()
        .filter(|dealt| counts_as_hit(**dealt))
        .map(|dealt| dealt.amount)
        .fold(0.0, f32::max);
    RunFeats::raise(&mut run, Feat::StrongestHit, strongest.round() as u32);
}

fn note_longest_chain(chains: Res<KillChains>, mut run: ResMut<RunFeats>) {
    RunFeats::raise(&mut run, Feat::LongestChain, chains.longest());
}

fn note_richest_spoils(gold: Res<RoundGold>, mut run: ResMut<RunFeats>) {
    RunFeats::raise(&mut run, Feat::RichestSpoils, gold.total());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::decrees::{Decree, Decrees};
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::loadout::RunLoadout;
    use crate::meta::profile::Profile;
    use crate::meta::trials::Trial;
    use crate::rounds::StartBattle;
    use crate::rounds::reign::VictoryWon;
    use crate::units::Unit;
    use crate::units::combat::{DamageScale, Health, LastAttacker, Strike};
    use crate::units::decree_effects::DeathTriggerQueue;
    use crate::units::shield::ShieldBroken;

    fn dealt(team: Team, origin: DamageOrigin) -> DamageDealt {
        DamageDealt {
            target: Entity::PLACEHOLDER,
            team: Some(team),
            origin,
            amount: 1.0,
        }
    }

    #[test]
    fn only_hits_of_the_player_side_on_enemies_count() {
        for origin in [
            DamageOrigin::Troop,
            DamageOrigin::Tower,
            DamageOrigin::Keep,
            DamageOrigin::Power,
        ] {
            assert!(counts_as_hit(dealt(Team::Enemy, origin)), "{origin:?}");
            assert!(!counts_as_hit(dealt(Team::Player, origin)), "{origin:?}");
        }
        for origin in [DamageOrigin::Reaction, DamageOrigin::Unknown] {
            assert!(!counts_as_hit(dealt(Team::Enemy, origin)), "{origin:?}");
        }
    }

    #[test]
    fn a_run_outdoes_only_the_feats_it_beats() {
        let mut best = Feats::new(500, 9, 100);
        let run = Feats::new(700, 9, 80);
        let beaten = feat_lines(&run, &best).map(|line| line.beaten);
        assert_eq!(beaten, [true, false, false]);
        best.outdo(run);
        assert_eq!(best, Feats::new(700, 9, 100));
        assert!(!run.beats(&best, Feat::StrongestHit));
    }

    #[test]
    fn the_amounts_read_in_their_own_unit() {
        assert_eq!(Feat::StrongestHit.amount(412), "412 de dano");
        assert_eq!(Feat::LongestChain.amount(1), "1 abate");
        assert_eq!(Feat::LongestChain.amount(7), "7 abates");
        assert_eq!(Feat::RichestSpoils.amount(230), "230 de ouro");
        assert_eq!(Feat::LongestChain.amount(0), "nenhum");
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn feats(sim: &Sim) -> Feats {
        sim.resource::<RunFeats>().0
    }

    fn battle(decrees: &[Decree]) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().insert_resource(Decrees::with(decrees));
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Battle);
        for fighter in fighters(&mut sim, |_| true) {
            sim.world_mut().entity_mut(fighter).insert(DamageScale(0.0));
        }
        sim
    }

    fn fighters(sim: &mut Sim, wanted: impl Fn(Team) -> bool) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<(Entity, &Team), With<Unit>>()
            .iter(sim.world())
            .filter(|(_, team)| wanted(**team))
            .map(|(entity, _)| entity)
            .collect()
    }

    fn huddle(sim: &mut Sim, units: &[Entity]) {
        let at = sim.get::<Transform>(units[0]);
        for (index, unit) in units.iter().enumerate() {
            let aside = Vec3::X * 24.0 * index as f32;
            sim.edit::<Transform>(*unit, |place| {
                place.translation = at.translation + aside;
            });
        }
    }

    fn frail(sim: &mut Sim, units: &[Entity]) {
        for unit in units {
            sim.edit::<Health>(*unit, |health| health.current = 1.0);
        }
    }

    fn retire(sim: &mut Sim) {
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Retired);
        sim.step();
    }

    #[test]
    fn the_strongest_hit_ignores_the_life_that_was_left() {
        let mut sim = battle(&[]);
        let attacker = fighters(&mut sim, |team| team == Team::Player)[0];
        let target = fighters(&mut sim, |team| team == Team::Enemy)[0];
        frail(&mut sim, &[target]);
        let damage = 640.0;
        sim.world_mut().write_message(Strike {
            attacker,
            target,
            damage,
        });
        sim.step();
        assert_eq!(feats(&sim).value(Feat::StrongestHit), 640);
    }

    #[test]
    fn the_strongest_hit_counts_only_what_the_weight_of_gold_lets_through() {
        let mut sim = battle(&[]);
        sim.world_mut().resource_mut::<RunLoadout>().trial = Some(Trial::GoldWeight);
        sim.world_mut().resource_mut::<Treasury>().gold = 45;
        let attacker = fighters(&mut sim, |team| team == Team::Player)[0];
        let target = fighters(&mut sim, |team| team == Team::Enemy)[0];
        sim.world_mut().write_message(Strike {
            attacker,
            target,
            damage: 640.0,
        });
        sim.step();
        assert_eq!(feats(&sim).value(Feat::StrongestHit), 45);
    }

    #[test]
    fn falling_to_the_exhaustion_is_not_a_hit() {
        let mut sim = battle(&[]);
        {
            let mut balance = sim.world_mut().resource_mut::<Balance>();
            balance.warrior_combat.damage = 0.0;
            balance.lancer_combat.damage = 0.0;
            balance.archer_combat.damage = 0.0;
        }
        assert!(sim.run_until(240.0, |sim| phase(sim) != RunPhase::Battle));
        assert_eq!(feats(&sim).value(Feat::StrongestHit), 0);
    }

    #[test]
    fn a_mercy_blow_that_keeps_killing_grows_one_chain_across_frames() {
        let mut sim = battle(&[Decree::MercyBlow]);
        let killer = fighters(&mut sim, |team| team == Team::Player)[0];
        let foes = fighters(&mut sim, |team| team == Team::Enemy);
        assert!(foes.len() >= 3);
        huddle(&mut sim, &foes);
        frail(&mut sim, &foes);
        sim.world_mut()
            .entity_mut(foes[0])
            .insert(LastAttacker(killer));
        sim.edit::<Health>(foes[0], |health| health.current = -500.0);
        sim.step();
        assert_eq!(feats(&sim).value(Feat::LongestChain), 0);
        assert!(sim.run_until(5.0, |sim| phase(sim) != RunPhase::Battle));
        let chain = feats(&sim).value(Feat::LongestChain);
        assert_eq!(chain, foes.len() as u32 - 1);
    }

    #[test]
    fn the_blast_of_a_fallen_troop_and_of_a_broken_shield_open_their_own_chains() {
        for decree in [Decree::ExplosiveDeath, Decree::Retribution] {
            let mut sim = battle(&[decree]);
            let troop = fighters(&mut sim, |team| team == Team::Player)[0];
            let foes = fighters(&mut sim, |team| team == Team::Enemy);
            huddle(&mut sim, &[vec![troop], foes.clone()].concat());
            frail(&mut sim, &foes);
            sim.step();
            match decree {
                Decree::ExplosiveDeath => {
                    sim.edit::<Health>(troop, |health| health.current = 0.0);
                }
                _ => {
                    sim.world_mut().write_message(ShieldBroken {
                        troop,
                        absorbed: 50.0,
                    });
                }
            }
            sim.run_secs(0.3);
            let chain = feats(&sim).value(Feat::LongestChain);
            assert!(chain >= 2, "{decree:?}: {chain}");
        }
    }

    #[test]
    fn a_dropped_reaction_only_ends_the_chain() {
        let mut sim = battle(&[Decree::MercyBlow]);
        sim.world_mut()
            .resource_mut::<Balance>()
            .limits
            .max_queued_death_triggers = 0;
        let foes = fighters(&mut sim, |team| team == Team::Enemy);
        huddle(&mut sim, &foes);
        sim.edit::<Health>(foes[0], |health| health.current = -500.0);
        sim.step();
        sim.step();
        assert_eq!(sim.resource::<DeathTriggerQueue>().dropped, 1);
        assert_eq!(feats(&sim).value(Feat::LongestChain), 0);
        assert!(sim.is_alive(foes[1]));
    }

    #[test]
    fn the_richest_spoils_sum_every_source_and_keep_the_best_one() {
        let mut sim = battle(&[]);
        let foes = fighters(&mut sim, |team| team == Team::Enemy);
        for foe in &foes {
            sim.edit::<Health>(*foe, |health| health.current = 0.0);
        }
        assert!(sim.run_until(5.0, |sim| phase(sim) == RunPhase::Spoils));
        let gold = sim.resource::<RoundGold>();
        assert!(gold.from_kills > 0);
        assert_eq!(feats(&sim).value(Feat::RichestSpoils), gold.total());
    }

    #[test]
    fn a_run_writes_to_the_profile_only_the_feats_it_beat() {
        let mut sim = Sim::new_run();
        sim.step();
        let world = sim.world_mut();
        world.resource_mut::<Profile>().feats = Feats::new(500, 9, 100);
        world.insert_resource(RunFeats(Feats::new(700, 3, 100)));
        world.write_message(VictoryWon);
        sim.step();
        assert_eq!(sim.resource::<Profile>().feats, Feats::new(500, 9, 100));
        retire(&mut sim);
        assert_eq!(sim.resource::<Profile>().feats, Feats::new(700, 9, 100));
    }
}
