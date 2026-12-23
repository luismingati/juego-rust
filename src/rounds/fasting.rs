use bevy::prelude::*;

use crate::board::Board;
use crate::board::ConstructionKind;
use crate::board::doctrines::{Doctrine, followers};
use crate::board::influence::{UpgradeKind, upgrade_sources};
use crate::cards::decrees::Decree;
use crate::cards::{CardId, Kingdom};
use crate::rounds::embargo::{Embargo, TodaysEmbargo};
use crate::rounds::{RunPhase, begin_battle};
use crate::units::exhaustion::rest_armies;
use crate::units::troops::TroopHealing;

pub struct FastingPlugin;

impl Plugin for FastingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(RunPhase::Battle),
            begin_the_fast.after(begin_battle).after(rest_armies),
        )
        .add_systems(OnExit(RunPhase::Battle), break_the_fast.after(rest_armies));
    }
}

pub fn can_heal(kingdom: &Kingdom) -> bool {
    let board = kingdom.board;
    board.count(ConstructionKind::Monastery) > 0
        || followers(board, Doctrine::Thirst).next().is_some()
        || an_altar_reaches_troops(board)
        || kingdom.decrees.count(Decree::Martyrs) > 0
        || kingdom.collection.has_power(CardId::DivineHeal)
}

fn an_altar_reaches_troops(board: &Board) -> bool {
    board
        .constructions()
        .filter(|(_, construction)| construction.kind.troop().is_some())
        .any(|(lot, _)| {
            upgrade_sources(board, lot)
                .into_iter()
                .any(|(_, upgrade)| upgrade == UpgradeKind::Altar)
        })
}

fn begin_the_fast(embargo: TodaysEmbargo, mut healing: ResMut<TroopHealing>) {
    healing.fasting = embargo.is(Embargo::Fasting);
}

fn break_the_fast(mut healing: ResMut<TroopHealing>) {
    healing.fasting = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::doctrines::{DOCTRINE_LEVEL, doctrine_home};
    use crate::board::levels::Specialization;
    use crate::board::{Construction, Lot, STARTING_SIZE};
    use crate::cards::CardCollection;
    use crate::cards::decrees::Decrees;
    use crate::cards::effects::PlayerCards;
    use crate::cards::fusions::Fusion;
    use crate::cards::powers::UsePower;
    use crate::cards::run_rules::RunRules;
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::rounds::embargo_drill::{
        impose, next_planning, planning_on, start_battle, win_battle,
    };
    use crate::rounds::traits::{WaveTrait, WaveTraits};
    use crate::rounds::{WaveEnemy, WaveSchedule};
    use crate::units::battle_cry::BattleStage;
    use crate::units::combat::{DamageScale, Health};
    use crate::units::exhaustion::Exhaustion;
    use crate::units::shield::Shield;
    use crate::units::{Team, UnitKind};
    use std::collections::BTreeMap;

    const TROOPS: Lot = Lot::new(1, 1);
    const HEALERS: Lot = Lot::new(1, 0);

    fn board_with(contents: &[(Lot, Construction)]) -> Board {
        let mut board = Board::new(STARTING_SIZE);
        for (lot, construction) in contents {
            board.place(*lot, *construction);
        }
        board
    }

    fn barracks() -> Construction {
        Construction::new(ConstructionKind::Barracks)
    }

    fn doctrine(doctrine: Doctrine) -> Construction {
        let (kind, specialization) = doctrine_home(doctrine).unwrap();
        Construction {
            level: DOCTRINE_LEVEL,
            doctrine: Some(doctrine),
            ..Construction::specialized(kind, specialization)
        }
    }

    fn heals(board: &Board, decrees: &[Decree], powers: &[CardId]) -> bool {
        let mut collection = CardCollection::default();
        for power in powers {
            collection.take_power(*power, powers.len());
        }
        can_heal(&Kingdom {
            board,
            collection: &collection,
            decrees: &Decrees::with(decrees),
            castle_wounded: false,
            rules: RunRules::STANDARD,
            dawn: Default::default(),
        })
    }

    #[test]
    fn a_kingdom_without_healing_never_fasts() {
        let board = board_with(&[(TROOPS, barracks())]);
        assert!(!heals(&board, &[Decree::Aegis], &[CardId::WarCry]));
    }

    #[test]
    fn each_source_of_healing_counts_alone() {
        let plain = board_with(&[(TROOPS, barracks())]);
        assert!(heals(&plain, &[Decree::Martyrs], &[]));
        assert!(heals(&plain, &[], &[CardId::DivineHeal]));
        let monks = Construction::new(ConstructionKind::Monastery);
        assert!(heals(&board_with(&[(HEALERS, monks)]), &[], &[]));
        let thirsty = board_with(&[(TROOPS, doctrine(Doctrine::Thirst))]);
        assert!(heals(&thirsty, &[], &[]));
        let mut cathedral = board_with(&[(
            HEALERS,
            Construction::at_level(ConstructionKind::Monastery, 3),
        )]);
        cathedral.transform(HEALERS, Fusion::Cathedral);
        assert!(heals(&cathedral, &[], &[]));
    }

    #[test]
    fn an_altar_only_counts_when_it_reaches_troops() {
        let mut board = board_with(&[(TROOPS, barracks())]);
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Altar);
        assert!(!heals(&board, &[], &[]));
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Altar);
        assert!(heals(&board, &[], &[]));
    }

    struct Source {
        name: &'static str,
        board: Board,
        decrees: Vec<Decree>,
        wounded_to: f32,
        act: fn(&mut Sim),
    }

    impl Source {
        fn of(name: &'static str, board: Board) -> Self {
            Self {
                name,
                board,
                decrees: Vec::new(),
                wounded_to: 0.5,
                act: |_| {},
            }
        }
    }

    fn with_healers(healers: Construction) -> Board {
        board_with(&[(TROOPS, barracks()), (HEALERS, healers)])
    }

    fn units_of(sim: &mut Sim, wanted: Team) -> Vec<(Entity, UnitKind)> {
        sim.world_mut()
            .query::<(Entity, &Team, &UnitKind, &Health)>()
            .iter(sim.world())
            .filter(|(_, team, _, health)| **team == wanted && !health.is_dead())
            .map(|(entity, _, kind, _)| (entity, *kind))
            .collect()
    }

    fn one_of(sim: &mut Sim, team: Team, wanted: UnitKind) -> Entity {
        units_of(sim, team)
            .into_iter()
            .find(|(_, kind)| *kind == wanted)
            .map(|(entity, _)| entity)
            .unwrap()
    }

    fn lose_a_monk_beside_the_warriors(sim: &mut Sim) {
        let warrior = one_of(sim, Team::Player, UnitKind::Warrior);
        let at = sim.get::<Transform>(warrior).translation;
        let monk = one_of(sim, Team::Player, UnitKind::Monk);
        sim.edit::<Transform>(monk, |transform| transform.translation = at);
        sim.edit::<Health>(monk, |health| health.current = 0.0);
    }

    fn bring_a_foe_to_the_warriors(sim: &mut Sim) {
        let warrior = one_of(sim, Team::Player, UnitKind::Warrior);
        let at = sim.get::<Transform>(warrior).translation;
        let foe = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(20, 6));
        sim.world_mut().entity_mut(foe).insert(DamageScale(0.0));
        sim.edit::<Transform>(foe, |transform| {
            transform.translation = at + Vec3::X * 30.0;
        });
        sim.edit::<Health>(foe, |health| *health = Health::full(1e6));
    }

    fn sources() -> Vec<Source> {
        let monastery = Construction::new(ConstructionKind::Monastery);
        let area = Construction::specialized(ConstructionKind::Monastery, Specialization::AreaHeal);
        let mut altar = board_with(&[(TROOPS, barracks())]);
        altar.place_upgrade(Lot::new(0, 0), UpgradeKind::Altar);
        let mut cathedral = with_healers(area);
        cathedral.transform(HEALERS, Fusion::Cathedral);
        let plain = || board_with(&[(TROOPS, barracks())]);
        vec![
            Source::of("monges", with_healers(monastery)),
            Source::of("Cura em área", with_healers(area)),
            Source::of("Altar", altar),
            Source::of("Catedral", cathedral),
            Source {
                decrees: vec![Decree::Martyrs],
                act: lose_a_monk_beside_the_warriors,
                ..Source::of("Mártires", with_healers(monastery))
            },
            Source {
                act: lose_a_monk_beside_the_warriors,
                ..Source::of(
                    "Relicário",
                    with_healers(Construction::specialized(
                        ConstructionKind::Monastery,
                        Specialization::Reliquary,
                    )),
                )
            },
            Source {
                act: lose_a_monk_beside_the_warriors,
                ..Source::of(
                    "Relíquia caída",
                    with_healers(doctrine(Doctrine::FallenRelic)),
                )
            },
            Source {
                wounded_to: 0.1,
                ..Source::of("Entrega", with_healers(doctrine(Doctrine::Offering)))
            },
            Source {
                act: bring_a_foe_to_the_warriors,
                ..Source::of("Sede", board_with(&[(TROOPS, doctrine(Doctrine::Thirst))]))
            },
            Source {
                act: |sim| {
                    let warrior = one_of(sim, Team::Player, UnitKind::Warrior);
                    let target = Some(sim.pos(warrior));
                    sim.world_mut().write_message(UsePower { slot: 0, target });
                },
                ..Source::of("Cura divina", plain())
            },
            Source {
                act: |sim| {
                    for (enemy, _) in units_of(sim, Team::Enemy) {
                        sim.world_mut()
                            .entity_mut(enemy)
                            .insert(WaveTraits::one(WaveTrait::Regenerating));
                    }
                },
                ..Source::of("Regenerante", plain())
            },
            Source {
                decrees: vec![Decree::Aegis],
                wounded_to: 1.0,
                ..Source::of("Égide", with_healers(monastery))
            },
        ]
    }

    fn calm(balance: &mut Balance) {
        for kind in [UnitKind::Warrior, UnitKind::Lancer, UnitKind::Archer] {
            balance.unit_mut(kind).speed = 0.0;
        }
        for kind in [UnitKind::Lancer, UnitKind::Archer] {
            balance.combat_mut(kind).damage = 0.0;
        }
    }

    fn fighting(source: &Source) -> Sim {
        let mut sim = planning_on(3);
        calm(&mut sim.world_mut().resource_mut::<Balance>());
        *sim.world_mut().resource_mut::<Board>() = source.board.clone();
        sim.world_mut()
            .insert_resource(Decrees::with(&source.decrees));
        sim.world_mut()
            .resource_mut::<PlayerCards>()
            .collection
            .take_power(CardId::DivineHeal, 4);
        sim.step();
        sim
    }

    fn join_the_battle(sim: &mut Sim) {
        start_battle(sim);
        assert!(sim.run_until(12.0, |sim| {
            sim.resource::<WaveSchedule>().released && !sim.resource::<BattleStage>().is_forming()
        }));
    }

    fn vitality(sim: &mut Sim) -> BTreeMap<Entity, f32> {
        sim.world_mut()
            .query::<(Entity, &Health, &Shield)>()
            .iter(sim.world())
            .map(|(entity, health, shield)| (entity, health.current + shield.amount))
            .collect()
    }

    fn recovered(sim: &mut Sim, source: &Source) -> f32 {
        for team in [Team::Player, Team::Enemy] {
            for (unit, _) in units_of(sim, team) {
                sim.edit::<Health>(unit, |health| {
                    health.current = health.max * source.wounded_to;
                });
            }
        }
        (source.act)(sim);
        let mut last = vitality(sim);
        let mut gained = 0.0;
        for _ in 0..12 {
            sim.run_secs(0.5);
            let now = vitality(sim);
            for (unit, vitality) in &now {
                let before = last.get(unit).copied().unwrap_or(*vitality);
                gained += (vitality - before).max(0.0);
            }
            last = now;
        }
        gained
    }

    #[test]
    fn no_source_heals_nor_shields_on_the_day_of_the_fast_and_all_do_on_the_next() {
        for source in sources() {
            let mut sim = fighting(&source);
            impose(&mut sim, Embargo::Fasting);
            join_the_battle(&mut sim);
            assert_eq!(recovered(&mut sim, &source), 0.0, "{}", source.name);
            win_battle(&mut sim);
            next_planning(&mut sim);
            join_the_battle(&mut sim);
            assert!(recovered(&mut sim, &source) > 0.0, "{}", source.name);
        }
    }

    #[test]
    fn a_fasting_monk_does_not_give_its_life_for_nothing() {
        let source = Source {
            wounded_to: 0.1,
            ..Source::of("Entrega", with_healers(doctrine(Doctrine::Offering)))
        };
        let mut sim = fighting(&source);
        impose(&mut sim, Embargo::Fasting);
        join_the_battle(&mut sim);
        let troops = units_of(&mut sim, Team::Player).len();
        recovered(&mut sim, &source);
        assert_eq!(units_of(&mut sim, Team::Player).len(), troops);
    }

    fn wounds_of_the_purge(embargo: Option<Embargo>) -> f32 {
        let source = Source {
            act: |sim| {
                bring_a_foe_to_the_warriors(sim);
                for (troop, kind) in units_of(sim, Team::Player) {
                    if kind == UnitKind::Warrior {
                        sim.world_mut().entity_mut(troop).insert(DamageScale(0.0));
                    }
                }
            },
            ..Source::of("Purificação", with_healers(doctrine(Doctrine::Purge)))
        };
        let mut sim = fighting(&source);
        sim.world_mut()
            .resource_mut::<Balance>()
            .combat_mut(UnitKind::Warrior)
            .damage = 0.0;
        if let Some(embargo) = embargo {
            impose(&mut sim, embargo);
        }
        join_the_battle(&mut sim);
        recovered(&mut sim, &source);
        sim.world_mut()
            .query::<(&Team, &Health)>()
            .iter(sim.world())
            .filter(|(team, health)| **team == Team::Enemy && health.max == 1e6)
            .map(|(_, health)| health.max - health.current)
            .sum()
    }

    #[test]
    fn without_healing_the_purge_wounds_nobody() {
        assert!(wounds_of_the_purge(None) > 0.0);
        assert_eq!(wounds_of_the_purge(Some(Embargo::Fasting)), 0.0);
    }

    #[test]
    fn the_exhaustion_still_begins_on_a_day_of_fasting() {
        let source = Source::of("Quartel", board_with(&[(TROOPS, barracks())]));
        let mut sim = fighting(&source);
        impose(&mut sim, Embargo::Fasting);
        join_the_battle(&mut sim);
        sim.run_secs(1.0);
        assert!(!sim.resource::<Exhaustion>().begun);
        let start = sim.resource::<Balance>().exhaustion.start_secs;
        sim.world_mut().resource_mut::<Exhaustion>().fought_secs = start;
        sim.step();
        assert!(sim.resource::<Exhaustion>().begun);
        assert!(sim.count::<WaveEnemy>() > 0);
    }
}
