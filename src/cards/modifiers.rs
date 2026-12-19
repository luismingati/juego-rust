use std::sync::LazyLock;

use bevy::prelude::*;

use crate::buildings::{Building, Foundation, Trained};
use crate::cards::effects::PlayerCards;
use crate::cards::{CardCollection, CardId};
use crate::core::balance::{Balance, CombatStats};
use crate::economy::ResourceKind;
use crate::game::GameSet;
use crate::units::combat::Health;
use crate::units::{AttackPose, Team, UnitAnim, UnitKind, unit_anim_duration};

pub struct ModifiersPlugin;

impl Plugin for ModifiersPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DamageBlocked>().add_systems(
            FixedUpdate,
            (sync_building_health, promote_veterans).in_set(GameSet::Ai),
        );
    }
}

pub struct ModifiersViewPlugin;

impl Plugin for ModifiersViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show_guard_pose);
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageBlocked {
    pub unit: Entity,
}

const MAX_BLOCK_FRACTION: f32 = 0.9;

static NO_UPGRADES: LazyLock<CardCollection> = LazyLock::new(CardCollection::default);

pub fn upgrades_for(cards: &PlayerCards, team: Team) -> &CardCollection {
    match team {
        Team::Player => &cards.collection,
        Team::Enemy => &NO_UPGRADES,
    }
}

fn stacks(collection: &CardCollection, id: CardId) -> f32 {
    collection.upgrade_count(id) as f32
}

fn bonus(collection: &CardCollection, id: CardId) -> f32 {
    id.def().values.amount * stacks(collection, id)
}

fn secondary_bonus(collection: &CardCollection, id: CardId) -> f32 {
    id.def().values.secondary * stacks(collection, id)
}

fn owned_amount(collection: &CardCollection, id: CardId) -> Option<f32> {
    (collection.upgrade_count(id) > 0).then(|| id.def().values.amount)
}

pub fn is_troop(kind: UnitKind) -> bool {
    kind != UnitKind::Pawn
}

pub fn damage_multiplier(collection: &CardCollection, kind: UnitKind) -> f32 {
    match kind {
        UnitKind::Warrior => 1.0 + bonus(collection, CardId::Fencing),
        UnitKind::Archer => 1.0 + bonus(collection, CardId::IronArrows),
        _ => 1.0,
    }
}

pub fn range_multiplier(collection: &CardCollection, kind: UnitKind) -> f32 {
    match kind {
        UnitKind::Lancer => 1.0 + bonus(collection, CardId::LongSpears),
        UnitKind::Archer => 1.0 + bonus(collection, CardId::Longbow),
        _ => 1.0,
    }
}

pub fn sweep_width_multiplier(collection: &CardCollection) -> f32 {
    1.0 + secondary_bonus(collection, CardId::LongSpears)
}

pub fn speed_multiplier(collection: &CardCollection, kind: UnitKind) -> f32 {
    if is_troop(kind) {
        1.0 + bonus(collection, CardId::Boots)
    } else {
        1.0
    }
}

pub fn heal_multiplier(collection: &CardCollection) -> f32 {
    1.0 + bonus(collection, CardId::Blessing)
}

pub fn pilgrim_heal_radius(collection: &CardCollection) -> Option<f32> {
    owned_amount(collection, CardId::Pilgrims)
}

pub fn block_fraction(collection: &CardCollection, kind: UnitKind) -> f32 {
    match kind {
        UnitKind::Warrior => bonus(collection, CardId::Shields).min(MAX_BLOCK_FRACTION),
        _ => 0.0,
    }
}

pub fn blocked_damage(damage: f32, block: f32) -> f32 {
    damage * (1.0 - block.clamp(0.0, 1.0))
}

pub fn veteran_health_multiplier(collection: &CardCollection, kind: UnitKind) -> f32 {
    if is_troop(kind) {
        1.0 + bonus(collection, CardId::Veterans)
    } else {
        1.0
    }
}

pub fn gather_speed_multiplier(collection: &CardCollection, resource: ResourceKind) -> f32 {
    match resource {
        ResourceKind::Wood => 1.0 + bonus(collection, CardId::SharpAxes),
        ResourceKind::Gold => 1.0 + bonus(collection, CardId::ReinforcedPickaxes),
        ResourceKind::Meat => 1.0,
    }
}

pub fn carry_bonus(collection: &CardCollection) -> u32 {
    bonus(collection, CardId::Backpacks) as u32
}

pub fn extra_sheep(collection: &CardCollection) -> u32 {
    bonus(collection, CardId::Herding) as u32
}

pub fn sheep_respawn_speed_multiplier(collection: &CardCollection) -> f32 {
    1.0 + secondary_bonus(collection, CardId::Herding)
}

pub fn income_multiplier(collection: &CardCollection) -> f32 {
    1.0 + bonus(collection, CardId::Taxes)
}

pub fn house_population_bonus(collection: &CardCollection, base: u32) -> u32 {
    base + bonus(collection, CardId::WideHouses) as u32
}

pub fn pays_upkeep(collection: &CardCollection, kind: UnitKind) -> bool {
    kind != UnitKind::Pawn || collection.upgrade_count(CardId::Rations) == 0
}

pub fn training_speed_multiplier(collection: &CardCollection) -> f32 {
    1.0 + bonus(collection, CardId::Recruitment)
}

pub fn building_health_multiplier(collection: &CardCollection) -> f32 {
    1.0 + bonus(collection, CardId::Masonry)
}

pub fn construction_speed_multiplier(collection: &CardCollection) -> f32 {
    1.0 + bonus(collection, CardId::Carpenters)
}

pub fn repair_cost_multiplier(collection: &CardCollection) -> f32 {
    (1.0 - secondary_bonus(collection, CardId::Carpenters)).max(0.0)
}

pub fn tower_range_multiplier(collection: &CardCollection) -> f32 {
    1.0 + bonus(collection, CardId::Watchtowers)
}

pub fn tower_splash_radius(collection: &CardCollection) -> Option<f32> {
    owned_amount(collection, CardId::FireArrows)
}

pub fn kill_gold(collection: &CardCollection, base: u32) -> u32 {
    let multiplier = owned_amount(collection, CardId::Plunder).unwrap_or(1.0);
    (base as f32 * multiplier).round() as u32
}

pub fn faster_secs(base_secs: f32, speed_multiplier: f32) -> f32 {
    base_secs / speed_multiplier.max(f32::EPSILON)
}

pub fn combat_stats(balance: &Balance, collection: &CardCollection, kind: UnitKind) -> CombatStats {
    let base = *balance.combat(kind);
    CombatStats {
        damage: base.damage * damage_multiplier(collection, kind),
        range: base.range * range_multiplier(collection, kind),
        ..base
    }
}

pub fn detection_radius(balance: &Balance, collection: &CardCollection, kind: UnitKind) -> f32 {
    match kind {
        UnitKind::Archer => balance
            .detection_radius
            .max(combat_stats(balance, collection, kind).range),
        _ => balance.detection_for(kind),
    }
}

pub fn rescaled_health(health: Health, new_max: f32) -> Health {
    Health {
        current: health.fraction() * new_max,
        max: new_max,
    }
}

fn sync_building_health(
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    mut buildings: Query<(&Building, &Team, &mut Health), Without<Foundation>>,
) {
    for (building, team, mut health) in &mut buildings {
        let multiplier = building_health_multiplier(upgrades_for(&cards, *team));
        let wanted = balance.building(building.kind).max_health * multiplier;
        if (health.max - wanted).abs() > f32::EPSILON && !health.is_dead() {
            *health = rescaled_health(*health, wanted);
        }
    }
}

fn promote_veterans(
    mut commands: Commands,
    cards: Res<PlayerCards>,
    mut recruits: Query<(Entity, &UnitKind, &Team, &mut Health), With<Trained>>,
) {
    for (entity, kind, team, mut health) in &mut recruits {
        let multiplier = veteran_health_multiplier(upgrades_for(&cards, *team), *kind);
        *health = Health::full(health.max * multiplier);
        commands.entity(entity).remove::<Trained>();
    }
}

fn show_guard_pose(
    mut commands: Commands,
    mut blocks: MessageReader<DamageBlocked>,
    units: Query<&UnitKind, Without<AttackPose>>,
) {
    for block in blocks.read() {
        let Ok(kind) = units.get(block.unit) else {
            continue;
        };
        let anim = UnitAnim::Guard;
        commands.entity(block.unit).try_insert(AttackPose {
            timer: Timer::from_seconds(unit_anim_duration(*kind, anim), TimerMode::Once),
            anim,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::balance::CardBalance;

    fn with(cards: &[CardId]) -> CardCollection {
        let mut collection = CardCollection::default();
        for card in cards {
            collection.apply_pick(*card, &CardBalance::default());
        }
        collection
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn no_upgrades_means_no_change() {
        let none = CardCollection::default();
        for kind in [UnitKind::Pawn, UnitKind::Warrior, UnitKind::Archer] {
            assert_eq!(damage_multiplier(&none, kind), 1.0);
            assert_eq!(range_multiplier(&none, kind), 1.0);
            assert_eq!(speed_multiplier(&none, kind), 1.0);
            assert_eq!(block_fraction(&none, kind), 0.0);
        }
        assert_eq!(carry_bonus(&none), 0);
        assert_eq!(kill_gold(&none, 7), 7);
        assert_eq!(pilgrim_heal_radius(&none), None);
        assert_eq!(tower_splash_radius(&none), None);
        assert!(pays_upkeep(&none, UnitKind::Pawn));
    }

    #[test]
    fn fencing_stacks_on_warriors_only() {
        let one = with(&[CardId::Fencing]);
        let three = with(&[CardId::Fencing; 3]);
        assert!(close(damage_multiplier(&one, UnitKind::Warrior), 1.15));
        assert!(close(damage_multiplier(&three, UnitKind::Warrior), 1.45));
        assert_eq!(damage_multiplier(&three, UnitKind::Lancer), 1.0);
    }

    #[test]
    fn fencing_never_exceeds_its_maximum() {
        let four = with(&[CardId::Fencing; 4]);
        assert_eq!(four.upgrade_count(CardId::Fencing), 3);
    }

    #[test]
    fn iron_arrows_and_longbow_affect_archers() {
        let archer = with(&[CardId::Archery, CardId::IronArrows, CardId::Longbow]);
        assert!(close(damage_multiplier(&archer, UnitKind::Archer), 1.15));
        assert!(close(range_multiplier(&archer, UnitKind::Archer), 1.2));
        assert_eq!(range_multiplier(&archer, UnitKind::Warrior), 1.0);
    }

    #[test]
    fn long_spears_extend_reach_and_sweep() {
        let spears = with(&[CardId::Lancers, CardId::LongSpears, CardId::LongSpears]);
        assert!(close(range_multiplier(&spears, UnitKind::Lancer), 1.5));
        assert!(close(sweep_width_multiplier(&spears), 1.5));
    }

    #[test]
    fn boots_speed_up_troops_but_not_pawns() {
        let boots = with(&[CardId::Boots]);
        assert!(close(speed_multiplier(&boots, UnitKind::Monk), 1.1));
        assert_eq!(speed_multiplier(&boots, UnitKind::Pawn), 1.0);
    }

    #[test]
    fn shields_block_a_fraction_of_warrior_damage() {
        let shields = with(&[CardId::Shields, CardId::Shields]);
        assert!(close(block_fraction(&shields, UnitKind::Warrior), 0.4));
        assert_eq!(block_fraction(&shields, UnitKind::Archer), 0.0);
        assert!(close(blocked_damage(10.0, 0.2), 8.0));
        assert_eq!(blocked_damage(10.0, 2.0), 0.0);
    }

    #[test]
    fn veterans_boost_trained_troops_not_pawns() {
        let veterans = with(&[CardId::Veterans]);
        assert!(close(
            veteran_health_multiplier(&veterans, UnitKind::Warrior),
            1.25
        ));
        assert_eq!(veteran_health_multiplier(&veterans, UnitKind::Pawn), 1.0);
    }

    #[test]
    fn monk_upgrades() {
        let monks = with(&[CardId::Monastery, CardId::Blessing, CardId::Pilgrims]);
        assert!(close(heal_multiplier(&monks), 1.3));
        assert_eq!(pilgrim_heal_radius(&monks), Some(96.0));
    }

    #[test]
    fn economy_upgrades() {
        let economy = with(&[
            CardId::SharpAxes,
            CardId::SharpAxes,
            CardId::ReinforcedPickaxes,
            CardId::Herding,
            CardId::Taxes,
            CardId::WideHouses,
            CardId::Backpacks,
            CardId::Rations,
        ]);
        assert!(close(
            gather_speed_multiplier(&economy, ResourceKind::Wood),
            1.5
        ));
        assert!(close(
            gather_speed_multiplier(&economy, ResourceKind::Gold),
            1.25
        ));
        assert_eq!(gather_speed_multiplier(&economy, ResourceKind::Meat), 1.0);
        assert_eq!(extra_sheep(&economy), 2);
        assert!(close(sheep_respawn_speed_multiplier(&economy), 1.25));
        assert!(close(income_multiplier(&economy), 1.5));
        assert_eq!(house_population_bonus(&economy, 5), 7);
        assert_eq!(carry_bonus(&economy), 1);
        assert!(!pays_upkeep(&economy, UnitKind::Pawn));
        assert!(pays_upkeep(&economy, UnitKind::Warrior));
    }

    #[test]
    fn building_upgrades() {
        let builds = with(&[
            CardId::Masonry,
            CardId::Carpenters,
            CardId::Carpenters,
            CardId::Watchtowers,
            CardId::FireArrows,
            CardId::Plunder,
        ]);
        assert!(close(building_health_multiplier(&builds), 1.3));
        assert!(close(construction_speed_multiplier(&builds), 1.6));
        assert!(close(repair_cost_multiplier(&builds), 0.4));
        assert!(close(tower_range_multiplier(&builds), 1.25));
        assert_eq!(tower_splash_radius(&builds), Some(48.0));
        assert_eq!(kill_gold(&builds, 7), 14);
    }

    #[test]
    fn faster_secs_divides_by_speed() {
        assert!(close(faster_secs(12.0, 1.5), 8.0));
        assert_eq!(faster_secs(12.0, 1.0), 12.0);
    }

    #[test]
    fn rescaled_health_keeps_proportion() {
        let health = Health {
            current: 50.0,
            max: 100.0,
        };
        assert_eq!(
            rescaled_health(health, 130.0),
            Health {
                current: 65.0,
                max: 130.0
            }
        );
    }

    #[test]
    fn combat_stats_scale_damage_and_range() {
        let balance = Balance::default();
        let fencing = with(&[CardId::Fencing]);
        let stats = combat_stats(&balance, &fencing, UnitKind::Warrior);
        assert!(close(stats.damage, balance.warrior_combat.damage * 1.15));
        assert_eq!(stats.range, balance.warrior_combat.range);
        assert_eq!(stats.max_health, balance.warrior_combat.max_health);
    }

    #[test]
    fn longbow_extends_archer_detection() {
        let balance = Balance::default();
        let bow = with(&[CardId::Archery, CardId::Longbow, CardId::Longbow]);
        let none = CardCollection::default();
        assert!(
            detection_radius(&balance, &bow, UnitKind::Archer)
                > detection_radius(&balance, &none, UnitKind::Archer)
        );
    }

    #[test]
    fn enemies_never_receive_upgrades() {
        let cards = PlayerCards {
            collection: with(&[CardId::Fencing]),
            pity: crate::cards::PityCounter::new(&CardBalance::default()),
            free_reroll_used: false,
            pending_power: None,
        };
        let enemy = upgrades_for(&cards, Team::Enemy);
        assert_eq!(damage_multiplier(enemy, UnitKind::Warrior), 1.0);
        let player = upgrades_for(&cards, Team::Player);
        assert!(damage_multiplier(player, UnitKind::Warrior) > 1.0);
    }

    mod simulation {
        use super::*;
        use crate::buildings::{BuildingKind, Population};
        use crate::cards::effects::CardPicked;
        use crate::cards::{PlayerContext, generate_offer, is_offerable};
        use crate::core::orders::OrderKind;
        use crate::core::rng::GameRng;
        use crate::core::sim::Sim;
        use crate::economy::{Source, Stockpile};
        use crate::world::map::{PropKind, TILE};

        const TOUGH: f32 = 10_000.0;

        fn near(a: f32, b: f32) -> bool {
            (a - b).abs() < 1e-2
        }

        fn pick(sim: &mut Sim, card: CardId) {
            sim.world_mut().write_message(CardPicked(card));
            sim.step();
        }

        fn toughen(sim: &mut Sim, unit: Entity) {
            sim.edit::<Health>(unit, |h| *h = Health::full(TOUGH));
        }

        fn next_hit(sim: &mut Sim, victim: Entity) -> f32 {
            toughen(sim, victim);
            assert!(sim.run_until(5.0, |s| s.get::<Health>(victim).is_wounded()));
            TOUGH - sim.get::<Health>(victim).current
        }

        fn duel() -> (Sim, Entity, Entity) {
            let mut sim = Sim::new();
            let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 4));
            let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(5, 4));
            toughen(&mut sim, ally);
            toughen(&mut sim, enemy);
            (sim, ally, enemy)
        }

        fn count(sim: &Sim, card: CardId) -> u32 {
            sim.resource::<PlayerCards>().collection.upgrade_count(card)
        }

        #[test]
        fn fencing_boosts_existing_warriors_and_stacks_up_to_three() {
            let (mut sim, _, enemy) = duel();
            let base = sim.resource::<Balance>().warrior_combat.damage;
            assert!(near(next_hit(&mut sim, enemy), base));
            for stack in 1..=3 {
                pick(&mut sim, CardId::Fencing);
                let expected = base * (1.0 + 0.15 * stack as f32);
                assert!(near(next_hit(&mut sim, enemy), expected));
            }
            pick(&mut sim, CardId::Fencing);
            assert_eq!(count(&sim, CardId::Fencing), 3);
            assert!(near(next_hit(&mut sim, enemy), base * 1.45));
        }

        #[test]
        fn fencing_does_not_help_enemy_warriors() {
            let (mut sim, ally, _) = duel();
            pick(&mut sim, CardId::Fencing);
            let base = sim.resource::<Balance>().warrior_combat.damage;
            assert!(near(next_hit(&mut sim, ally), base));
        }

        #[test]
        fn maxed_upgrade_is_never_offered_again() {
            let mut sim = Sim::new_run();
            for _ in 0..2 {
                pick(&mut sim, CardId::Fencing);
            }
            let context = PlayerContext::new_run();
            let cards = sim.resource::<PlayerCards>();
            assert!(is_offerable(CardId::Fencing, &cards.collection, &context));
            pick(&mut sim, CardId::Fencing);
            let mut cards = sim.resource::<PlayerCards>();
            assert!(!is_offerable(CardId::Fencing, &cards.collection, &context));
            let balance = sim.resource::<Balance>();
            for seed in 0..300 {
                let mut rng = GameRng::seeded(seed);
                let offer = generate_offer(
                    1 + (seed % 8) as u32,
                    &cards.collection,
                    &context,
                    &mut rng,
                    &mut cards.pity,
                    false,
                    &balance.cards,
                );
                assert!(!offer.contains(&CardId::Fencing));
            }
        }

        #[test]
        fn shields_make_warriors_block_part_of_the_damage() {
            let (mut sim, ally, enemy) = duel();
            let base = sim.resource::<Balance>().warrior_combat.damage;
            pick(&mut sim, CardId::Shields);
            assert!(near(next_hit(&mut sim, ally), base * 0.8));
            pick(&mut sim, CardId::Shields);
            assert!(near(next_hit(&mut sim, ally), base * 0.6));
            assert!(near(next_hit(&mut sim, enemy), base));
        }

        fn walked(boots: u32) -> f32 {
            let mut sim = Sim::new();
            for _ in 0..boots {
                pick(&mut sim, CardId::Boots);
            }
            let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(3, 4));
            let start = sim.pos(warrior);
            sim.move_units(&[warrior], start + Vec2::X * 12.0 * TILE);
            sim.run_secs(2.0);
            sim.pos(warrior).distance(start)
        }

        #[test]
        fn boots_make_troops_walk_faster() {
            let plain = walked(0);
            let booted = walked(2);
            assert!(booted > plain * 1.15, "sem: {plain}, com: {booted}");
        }

        #[test]
        fn veterans_are_trained_with_more_health() {
            let mut sim = Sim::with_balance(|b| {
                b.starting_stock = Stockpile {
                    wood: 0,
                    gold: 500,
                    meat: 0,
                };
                b.warrior_training.train_secs = 0.5;
            });
            let barracks = sim.spawn_building(BuildingKind::Barracks, IVec2::new(8, 8));
            pick(&mut sim, CardId::Veterans);
            sim.order(
                &[],
                OrderKind::Train {
                    building: barracks,
                    unit: UnitKind::Warrior,
                },
            );
            sim.run_secs(2.0);
            let healths: Vec<Health> = sim
                .world_mut()
                .query::<(&UnitKind, &Health)>()
                .iter(sim.app.world())
                .filter(|(kind, _)| **kind == UnitKind::Warrior)
                .map(|(_, health)| *health)
                .collect();
            let base = sim.resource::<Balance>().warrior_combat.max_health;
            assert_eq!(healths, vec![Health::full(base * 1.25)]);
        }

        #[test]
        fn pilgrims_heal_every_wounded_ally_around_the_patient() {
            let mut sim = Sim::with_balance(|b| b.monk_heal = 5.0);
            for card in [CardId::Monastery, CardId::Blessing, CardId::Pilgrims] {
                pick(&mut sim, card);
            }
            sim.spawn_player(UnitKind::Monk, IVec2::new(4, 4));
            let a = sim.spawn_player(UnitKind::Warrior, IVec2::new(5, 4));
            let b = sim.spawn_player(UnitKind::Warrior, IVec2::new(5, 5));
            for unit in [a, b] {
                sim.edit::<Health>(unit, |h| h.current = 10.0);
            }
            let healed = |s: &mut Sim, unit| s.get::<Health>(unit).current > 10.0;
            assert!(sim.run_until(3.0, |s| healed(s, a) || healed(s, b)));
            assert!(healed(&mut sim, a) && healed(&mut sim, b));
            assert!(near(sim.get::<Health>(a).current, 10.0 + 5.0 * 1.3));
        }

        fn sim_with_tree() -> (Sim, Entity, Entity) {
            let mut sim = Sim::with_balance(|b| {
                b.pawn.speed = 4000.0;
                b.starting_stock = Stockpile::default();
                b.wood.work_secs = 2.0;
            });
            sim.spawn_castle();
            let tree = sim.spawn_prop(PropKind::Tree, IVec2::new(2, 7));
            let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(3, 7));
            (sim, tree, pawn)
        }

        #[test]
        fn backpacks_let_pawns_carry_one_more() {
            let (mut sim, tree, pawn) = sim_with_tree();
            pick(&mut sim, CardId::Backpacks);
            sim.gather(&[pawn], tree);
            assert!(sim.run_until(10.0, |s| s.resource::<Stockpile>().wood > 0));
            assert_eq!(sim.resource::<Stockpile>().wood, 6);
        }

        fn wood_after(secs: f32, axes: u32) -> u32 {
            let (mut sim, tree, pawn) = sim_with_tree();
            for _ in 0..axes {
                pick(&mut sim, CardId::SharpAxes);
            }
            sim.edit::<Source>(tree, |s| s.amount = 1000);
            sim.gather(&[pawn], tree);
            sim.run_secs(secs);
            sim.resource::<Stockpile>().wood
        }

        #[test]
        fn sharp_axes_gather_wood_faster() {
            let plain = wood_after(9.0, 0);
            let sharp = wood_after(9.0, 3);
            assert!(sharp > plain, "sem: {plain}, com: {sharp}");
        }

        #[test]
        fn wide_houses_raise_population_of_existing_houses() {
            let mut sim = Sim::new();
            sim.spawn_building(BuildingKind::House, IVec2::new(8, 8));
            sim.step();
            let balance = sim.resource::<Balance>();
            let before = sim.resource::<Population>().limit;
            assert_eq!(
                before,
                balance.base_population + balance.house_population_bonus
            );
            pick(&mut sim, CardId::WideHouses);
            sim.step();
            assert_eq!(sim.resource::<Population>().limit, before + 2);
        }

        #[test]
        fn masonry_raises_health_of_existing_and_new_buildings_keeping_proportion() {
            let mut sim = Sim::new();
            let barracks = sim.spawn_building(BuildingKind::Barracks, IVec2::new(8, 8));
            let base = sim.resource::<Balance>().barracks.max_health;
            sim.edit::<Health>(barracks, |h| h.current = base / 2.0);
            pick(&mut sim, CardId::Masonry);
            sim.step();
            let health = sim.get::<Health>(barracks);
            assert!(near(health.max, base * 1.3));
            assert!(near(health.current, base * 0.65));
            let house = sim.spawn_building(BuildingKind::House, IVec2::new(14, 8));
            sim.step();
            let house_base = sim.resource::<Balance>().house.max_health;
            assert_eq!(sim.get::<Health>(house), Health::full(house_base * 1.3));
        }

        const TOWER_MIN: IVec2 = IVec2::new(12, 6);

        fn tower_sim(cards: &[CardId]) -> Sim {
            let mut sim = Sim::with_balance(|b| {
                b.tower_attack.attack_interval = 0.5;
                b.detection_radius = 0.0;
            });
            for card in cards {
                pick(&mut sim, *card);
            }
            sim.spawn_building(BuildingKind::Tower, TOWER_MIN);
            sim
        }

        fn tower_reaches(cards: &[CardId]) -> bool {
            let mut sim = tower_sim(cards);
            let tiles = (sim.resource::<Balance>().tower_attack.range / TILE) as i32 + 1;
            let enemy = sim.spawn_enemy(UnitKind::Warrior, TOWER_MIN + IVec2::new(tiles, 0));
            sim.run_secs(3.0);
            sim.get::<Health>(enemy).is_wounded()
        }

        #[test]
        fn watchtowers_extend_tower_range() {
            assert!(!tower_reaches(&[]));
            assert!(tower_reaches(&[CardId::Watchtowers]));
        }

        fn splashed(cards: &[CardId]) -> usize {
            let mut sim = tower_sim(cards);
            let enemies = [
                sim.spawn_enemy(UnitKind::Warrior, TOWER_MIN + IVec2::new(4, 0)),
                sim.spawn_enemy(UnitKind::Warrior, TOWER_MIN + IVec2::new(4, 1)),
            ];
            let beside = sim.pos(enemies[0]) + Vec2::Y * 40.0;
            sim.edit::<Transform>(enemies[1], |t| t.translation = beside.extend(0.0));
            for enemy in enemies {
                toughen(&mut sim, enemy);
            }
            sim.run_secs(0.4);
            enemies
                .iter()
                .filter(|e| sim.get::<Health>(**e).is_wounded())
                .count()
        }

        #[test]
        fn fire_arrows_hit_enemies_around_the_target() {
            assert_eq!(splashed(&[]), 1);
            assert_eq!(splashed(&[CardId::Watchtowers, CardId::FireArrows]), 2);
        }
    }
}
