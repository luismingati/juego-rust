use bevy::prelude::*;

use crate::board::Board;
use crate::board::squads::SquadMember;
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::units::combat::{
    AttackStyle, CombatStep, Health, LastAttacker, Strike, Swing, are_enemies, attack_style,
    in_range,
};
use crate::units::damage::{DamageOrigin, Defenses, Hit, HitLedger};
use crate::units::troops::{Nocked, Projectile};
use crate::units::{Faction, Team, Unit};

pub struct LegendariesPlugin;

impl Plugin for LegendariesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, equip_legendary_members.before(GameSet::Ai))
            .add_systems(FixedUpdate, rain_volleys.in_set(CombatStep::Deliver))
            .add_systems(
                FixedUpdate,
                reflect_hits
                    .in_set(GameSet::Combat)
                    .after(CombatStep::Apply),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegendaryBalance {
    pub rain_arrows: usize,
    pub rain_damage: f32,
    pub fortress_reflect: f32,
}

impl Default for LegendaryBalance {
    fn default() -> Self {
        Self {
            rain_arrows: 3,
            rain_damage: 0.8,
            fortress_reflect: 0.4,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Volley {
    pub arrows: usize,
    pub fraction: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Thorns(pub f32);

pub fn volley_targets(
    main: Entity,
    from: Vec2,
    range: f32,
    extra: usize,
    enemies: impl IntoIterator<Item = (Entity, Vec2)>,
) -> Vec<Entity> {
    let mut near: Vec<(Entity, f32)> = enemies
        .into_iter()
        .filter(|(entity, pos)| *entity != main && in_range(from, *pos, range))
        .map(|(entity, pos)| (entity, from.distance_squared(pos)))
        .collect();
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    near.into_iter()
        .map(|(entity, _)| entity)
        .chain(std::iter::repeat(main))
        .take(extra)
        .collect()
}

pub fn reflected(damage: f32, fraction: f32) -> f32 {
    damage * fraction.max(0.0)
}

pub fn reflection_kills(health: Health, damage: f32) -> bool {
    !health.is_dead() && health.current - damage <= 0.0
}

pub fn equip_legendary(troop: &mut EntityCommands, fusion: Fusion, balance: &LegendaryBalance) {
    match fusion {
        Fusion::EternalRain => {
            troop.insert(Volley {
                arrows: balance.rain_arrows,
                fraction: balance.rain_damage,
            });
        }
        Fusion::IronFortress => {
            troop.insert(Thorns(balance.fortress_reflect));
        }
        Fusion::MartyrLegion | Fusion::Cathedral | Fusion::KingsTreasure => {}
    }
}

fn equip_legendary_members(
    mut commands: Commands,
    balance: Res<Balance>,
    board: Res<Board>,
    troops: Query<(Entity, &SquadMember), Added<SquadMember>>,
) {
    for (entity, member) in &troops {
        let legendary = board
            .construction(member.lot)
            .and_then(|construction| construction.legendary);
        if let Some(fusion) = legendary {
            let mut troop = commands.entity(entity);
            equip_legendary(&mut troop, fusion, &balance.constructions.legendaries);
        }
    }
}

fn rain_volleys(
    mut commands: Commands,
    balance: Res<Balance>,
    mut swings: MessageReader<Swing>,
    shooters: Query<(&Team, &Volley, Option<&Faction>)>,
    enemies: Query<(Entity, &Team, &Transform, &Health), With<Unit>>,
) {
    for swing in swings.read() {
        if attack_style(swing.kind) != AttackStyle::Projectile {
            continue;
        }
        let Ok((team, volley, faction)) = shooters.get(swing.attacker) else {
            continue;
        };
        let around = enemies
            .iter()
            .filter(|(_, other, _, health)| are_enemies(*team, **other) && !health.is_dead())
            .map(|(entity, _, t, _)| (entity, t.translation.truncate()));
        let range = balance.combat(swing.kind).range;
        let extra = volley.arrows.saturating_sub(1);
        for target in volley_targets(swing.target, swing.from, range, extra, around) {
            let aim = enemies
                .get(target)
                .map_or(swing.to, |(_, _, t, _)| t.translation.truncate());
            commands.spawn((
                Name::new("Arrow"),
                Projectile {
                    shooter: swing.attacker,
                    target,
                    damage: swing.damage * volley.fraction,
                    speed: balance.arrow_speed,
                    faction: faction.copied().unwrap_or(Faction::Blue),
                    heading: (aim - swing.from).normalize_or(Vec2::X),
                },
                Nocked::default(),
                Transform::from_translation(swing.from.extend(0.0)),
            ));
        }
    }
}

fn reflect_hits(
    mut commands: Commands,
    mut strikes: MessageReader<Strike>,
    thorns: Query<&Thorns>,
    mut attackers: Query<Defenses, With<Unit>>,
    mut ledger: HitLedger,
) {
    for strike in strikes.read() {
        let Ok(thorns) = thorns.get(strike.target) else {
            continue;
        };
        if strike.attacker == strike.target {
            continue;
        }
        if let Ok(mut attacker) = attackers.get_mut(strike.attacker) {
            let before = *attacker.health;
            let back = Hit::piercing(reflected(strike.damage, thorns.0), DamageOrigin::Reaction);
            let damage = attacker.suffer(strike.attacker, back, &mut ledger);
            if reflection_kills(before, damage) {
                commands
                    .entity(strike.attacker)
                    .insert(LastAttacker(strike.target));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::levels::{Specialization, TroopRank};
    use crate::board::refinements::{Refinement, RefinementSlot};
    use crate::board::specializations::KillBonus;
    use crate::board::squads::SquadMember;
    use crate::board::{Board, Construction, ConstructionKind, Lot};
    use crate::cards::CardId;
    use crate::cards::fusions::Fusion;
    use crate::cards::hand::{Hand, PlayCard};
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::StartBattle;
    use crate::ui::hand_view::valid_lots;
    use crate::units::combat::{DamageScale, Health};
    use crate::units::troops::Projectile;
    use crate::units::{Team, UnitKind};

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    #[test]
    fn a_volley_adds_the_nearest_enemies_in_range_and_repeats_the_target_when_alone() {
        let main = entity(1);
        let near = (entity(2), Vec2::new(100.0, 0.0));
        let nearer = (entity(3), Vec2::new(50.0, 0.0));
        let far = (entity(4), Vec2::new(900.0, 0.0));
        assert_eq!(
            volley_targets(main, Vec2::ZERO, 300.0, 2, [near, far, nearer]),
            vec![entity(3), entity(2)]
        );
        assert_eq!(
            volley_targets(main, Vec2::ZERO, 300.0, 2, [far, near]),
            vec![entity(2), main]
        );
        assert_eq!(
            volley_targets(main, Vec2::ZERO, 300.0, 2, []),
            vec![main, main]
        );
    }

    #[test]
    fn the_fortress_gives_back_a_share_of_the_blow() {
        assert_eq!(reflected(50.0, 0.4), 20.0);
        assert_eq!(reflected(50.0, -1.0), 0.0);
    }

    fn still_sim() -> Sim {
        Sim::with_balance(|b| {
            for kind in [UnitKind::Warrior, UnitKind::Archer] {
                b.unit_mut(kind).speed = 0.0;
            }
        })
    }

    fn enlist(sim: &mut Sim, unit: Entity, fusion: Option<Fusion>) {
        let balance = sim.resource::<Balance>();
        let rank = TroopRank::default();
        let mut commands = sim.world_mut().commands();
        let mut troop = commands.entity(unit);
        troop.insert((rank, DamageScale(rank.damage)));
        if let Some(fusion) = fusion {
            equip_legendary(&mut troop, fusion, &balance.constructions.legendaries);
        }
        sim.world_mut().flush();
    }

    fn first_volley(fusion: Option<Fusion>) -> usize {
        let mut sim = still_sim();
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(10, 10));
        enlist(&mut sim, archer, fusion);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(14, 10));
        sim.edit::<Health>(enemy, |h| *h = Health::full(10_000.0));
        assert!(sim.run_until(3.0, |sim| sim.count::<Projectile>() > 0));
        sim.count::<Projectile>()
    }

    #[test]
    fn an_archer_of_the_eternal_rain_fires_three_arrows_per_shot() {
        assert_eq!(first_volley(None), 1);
        assert_eq!(first_volley(Some(Fusion::EternalRain)), 3);
    }

    fn attacker_wounds(fusion: Option<Fusion>) -> (f32, f32) {
        let mut sim = still_sim();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        enlist(&mut sim, warrior, fusion);
        sim.edit::<Health>(warrior, |h| *h = Health::full(10_000.0));
        sim.edit::<TroopRank>(warrior, |rank| rank.damage = 0.0);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(11, 10));
        sim.edit::<Health>(enemy, |h| *h = Health::full(10_000.0));
        let hit = |sim: &mut Sim| 10_000.0 - sim.get::<Health>(warrior).current;
        assert!(sim.run_until(5.0, |sim| hit(sim) > 0.0));
        (hit(&mut sim), 10_000.0 - sim.get::<Health>(enemy).current)
    }

    #[test]
    fn whoever_strikes_a_warrior_of_the_iron_fortress_is_hurt_back() {
        let (_, plain) = attacker_wounds(None);
        assert_eq!(plain, 0.0);
        let (taken, given_back) = attacker_wounds(Some(Fusion::IronFortress));
        let reflect = LegendaryBalance::default().fortress_reflect;
        assert!(taken > 0.0);
        assert!((given_back - taken * reflect).abs() < 1e-3);
    }

    #[test]
    fn the_iron_fortress_gives_back_the_blow_its_shield_absorbed() {
        let mut sim = still_sim();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        enlist(&mut sim, warrior, Some(Fusion::IronFortress));
        sim.edit::<TroopRank>(warrior, |rank| rank.damage = 0.0);
        sim.edit::<crate::units::shield::Shield>(warrior, |shield| shield.amount = 10_000.0);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(11, 10));
        sim.edit::<Health>(enemy, |h| *h = Health::full(10_000.0));
        let absorbed =
            |sim: &Sim| 10_000.0 - sim.get::<crate::units::shield::Shield>(warrior).amount;
        assert!(sim.run_until(5.0, |sim| absorbed(sim) > 0.0));
        let reflect = LegendaryBalance::default().fortress_reflect;
        let given_back = 10_000.0 - sim.get::<Health>(enemy).current;
        assert!(!sim.get::<Health>(warrior).is_wounded());
        assert!((given_back - absorbed(&sim) * reflect).abs() < 1e-3);
    }

    #[test]
    fn only_the_blow_given_back_that_kills_claims_the_kill() {
        let wounded = Health {
            current: 10.0,
            max: 100.0,
        };
        assert!(reflection_kills(wounded, 10.0));
        assert!(!reflection_kills(wounded, 9.0));
        let fallen = Health {
            current: 0.0,
            max: 100.0,
        };
        assert!(!reflection_kills(fallen, 50.0));
    }

    fn gold_for_a_hunted_enemy_striking(fusion: Option<Fusion>) -> u32 {
        let mut sim = still_sim();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        enlist(&mut sim, warrior, fusion);
        sim.edit::<Health>(warrior, |h| *h = Health::full(10_000.0));
        let hunter = sim.world_mut().spawn(KillBonus(7)).id();
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(20, 10));
        sim.world_mut().entity_mut(enemy).insert((
            LastAttacker(hunter),
            crate::rounds::WaveEnemy {
                spec: crate::rounds::waves::EnemySpec::regular(UnitKind::Warrior),
                round: 1,
            },
        ));
        sim.edit::<Health>(enemy, |h| h.current = 0.0);
        sim.world_mut().write_message(Strike {
            attacker: enemy,
            target: warrior,
            damage: 50.0,
        });
        let before = sim.resource::<Treasury>().gold;
        sim.step();
        assert!(!sim.is_alive(enemy));
        sim.resource::<Treasury>().gold - before
    }

    #[test]
    fn the_fortress_does_not_steal_the_kill_of_a_hunting_archer() {
        let plain = gold_for_a_hunted_enemy_striking(None);
        assert!(plain >= 7);
        assert_eq!(
            gold_for_a_hunted_enemy_striking(Some(Fusion::IronFortress)),
            plain
        );
    }

    fn planning() -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
        sim
    }

    fn play(sim: &mut Sim, card: CardId, lot: Lot) {
        *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![card]);
        sim.world_mut().write_message(PlayCard {
            slot_in_hand: 0,
            lot: Some(lot),
        });
        sim.step();
        sim.step();
    }

    fn ripe(kind: ConstructionKind, specialization: Specialization) -> Construction {
        Construction {
            refinement: RefinementSlot::Chosen(Refinement::Reach),
            ..Construction::specialized(kind, specialization)
        }
    }

    const FIRST: Lot = Lot::new(0, 0);
    const SECOND: Lot = Lot::new(2, 0);
    const YOUNG: Lot = Lot::new(0, 2);
    const LIGHTHOUSE: Lot = Lot::new(2, 2);

    fn two_archeries(sim: &mut Sim) -> Construction {
        let archery = ripe(ConstructionKind::Archery, Specialization::FireArrows);
        let mut board = sim.world_mut().resource_mut::<Board>();
        board.place(FIRST, archery);
        board.place(SECOND, archery);
        board.place(YOUNG, Construction::at_level(ConstructionKind::Archery, 2));
        board.place_upgrade(LIGHTHOUSE, crate::board::influence::UpgradeKind::Lighthouse);
        archery
    }

    #[test]
    fn with_two_ripe_archeries_the_rain_goes_only_on_the_one_chosen() {
        let mut sim = planning();
        let archery = two_archeries(&mut sim);
        let board = sim.resource::<Board>();
        assert_eq!(valid_lots(CardId::EternalRain, &board), vec![FIRST, SECOND]);
        for refused in [YOUNG, LIGHTHOUSE, board.center()] {
            play(&mut sim, CardId::EternalRain, refused);
            assert_eq!(sim.resource::<Hand>().card(0), Some(CardId::EternalRain));
        }
        play(&mut sim, CardId::EternalRain, SECOND);
        let board = sim.resource::<Board>();
        assert_eq!(board.construction(FIRST), Some(archery));
        assert_eq!(
            board.construction(SECOND),
            Some(Construction {
                legendary: Some(Fusion::EternalRain),
                ..archery
            })
        );
    }

    #[test]
    fn the_iron_fortress_keeps_level_refinement_and_specialization() {
        let mut sim = planning();
        let barracks = ripe(ConstructionKind::Barracks, Specialization::Berserkers);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(FIRST, barracks);
        play(&mut sim, CardId::IronFortress, FIRST);
        assert_eq!(
            sim.resource::<Board>().construction(FIRST),
            Some(Construction {
                legendary: Some(Fusion::IronFortress),
                ..barracks
            })
        );
    }

    #[test]
    fn squads_of_transformed_buildings_carry_their_legendary_traits() {
        let mut sim = planning();
        {
            let mut board = sim.world_mut().resource_mut::<Board>();
            let mut archery = ripe(ConstructionKind::Archery, Specialization::FireArrows);
            archery.legendary = Some(Fusion::EternalRain);
            let mut barracks = ripe(ConstructionKind::Barracks, Specialization::Berserkers);
            barracks.legendary = Some(Fusion::IronFortress);
            board.place(FIRST, archery);
            board.place(SECOND, barracks);
            board.place(YOUNG, Construction::at_level(ConstructionKind::Archery, 2));
        }
        sim.world_mut().write_message(StartBattle);
        for _ in 0..3 {
            sim.step();
        }
        let troops: Vec<(Lot, bool, bool)> = sim
            .world_mut()
            .query::<(&SquadMember, &Team, Has<Volley>, Has<Thorns>)>()
            .iter(sim.world())
            .filter(|(_, team, ..)| **team == Team::Player)
            .map(|(member, _, volley, thorns)| (member.lot, volley, thorns))
            .collect();
        for lot in [FIRST, SECOND, YOUNG] {
            assert!(troops.iter().any(|(at, ..)| *at == lot), "{lot:?}");
        }
        for (lot, volley, thorns) in troops {
            assert_eq!(volley, lot == FIRST, "{lot:?}");
            assert_eq!(thorns, lot == SECOND, "{lot:?}");
        }
    }
}
