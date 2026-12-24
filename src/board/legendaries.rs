use std::collections::HashMap;

use bevy::prelude::*;

use crate::board::influence::UpgradeBoost;
use crate::board::refinements::houses_affecting;
use crate::board::specializations::LongSpear;
use crate::board::squads::SquadMember;
use crate::board::tower_doctrines::StormEye;
use crate::board::{Board, BoardBuilding, Lot, Squad, sync_board_buildings};
use crate::buildings::tower::{Barrage, TowerGun};
use crate::cards::CardId;
use crate::cards::fusions::Fusion;
use crate::cards::powers::war_cry::{Cry, WarCryBuff};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::units::battle_cry::battle_unleashed;
use crate::units::combat::{
    AttackStyle, CombatStep, Health, LastAttacker, Strike, Swing, are_enemies, attack_style,
    in_range,
};
use crate::units::damage::{DamageOrigin, Defenses, Hit, HitLedger};
use crate::units::troops::{Nocked, Projectile, in_sweep, sweep_victims};
use crate::units::{Faction, Team, Unit};

pub struct LegendariesPlugin;

impl Plugin for LegendariesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (
                equip_legendary_members,
                equip_legendary_towers.after(sync_board_buildings),
            )
                .before(GameSet::Ai),
        )
        .add_systems(
            FixedUpdate,
            beat_war_drums.run_if(battle_unleashed).before(GameSet::Ai),
        )
        .add_systems(
            FixedUpdate,
            (rain_volleys, pierce_the_horizon).in_set(CombatStep::Deliver),
        )
        .add_systems(
            FixedUpdate,
            (reflect_hits, brand_the_struck)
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
    pub citadel_squads: u32,
    pub inferno_exposure: f32,
}

impl Default for LegendaryBalance {
    fn default() -> Self {
        Self {
            rain_arrows: 3,
            rain_damage: 0.8,
            fortress_reflect: 0.4,
            citadel_squads: 2,
            inferno_exposure: 0.1,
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

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HorizonSpear;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Inferno {
    pub exposure: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct InfernoBrand {
    pub arrows: u32,
    pub exposure: f32,
}

impl InfernoBrand {
    pub fn heat(&self) -> f32 {
        self.exposure * self.arrows.saturating_sub(1) as f32
    }
}

pub fn horizon_victims(
    from: Vec2,
    to: Vec2,
    swept: f32,
    half_width: f32,
    enemies: impl IntoIterator<Item = (Entity, Vec2)>,
) -> Vec<Entity> {
    let beyond = enemies
        .into_iter()
        .filter(|(_, pos)| !in_sweep(from, to, swept, half_width, *pos));
    sweep_victims(from, to, f32::INFINITY, half_width, beyond)
}

fn citadel_copies(board: &Board, lot: Lot, balance: &LegendaryBalance) -> u32 {
    let in_citadel =
        houses_affecting(board, lot).any(|(_, house)| house.legendary == Some(Fusion::Citadel));
    match in_citadel {
        true => balance.citadel_squads - 1,
        false => 0,
    }
}

fn promised_copies(board: &Board, lot: Lot) -> u32 {
    board
        .construction(lot)
        .map_or(0, |construction| u32::from(construction.doubled))
}

pub fn multiplied_squad(
    squad: Squad,
    board: &Board,
    lot: Lot,
    balance: &LegendaryBalance,
) -> Squad {
    let copies = 1 + citadel_copies(board, lot, balance) + promised_copies(board, lot);
    Squad {
        size: squad.size * copies,
        ..squad
    }
}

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
        Fusion::HorizonSpears => {
            troop.insert(HorizonSpear);
        }
        Fusion::Bastille => {
            troop.insert(Barrage);
        }
        Fusion::Inferno => {
            troop.insert(Inferno {
                exposure: balance.inferno_exposure,
            });
        }
        Fusion::StormEye => {
            troop.insert(StormEye);
        }
        Fusion::MartyrLegion
        | Fusion::Cathedral
        | Fusion::KingsTreasure
        | Fusion::Citadel
        | Fusion::HolyBulwark
        | Fusion::WarDrums
        | Fusion::Renegades
        | Fusion::WildsTower
        | Fusion::BoneEngine
        | Fusion::RuinForge
        | Fusion::BrothersInArms => {}
    }
}

fn brand_the_struck(
    mut commands: Commands,
    mut strikes: MessageReader<Strike>,
    archers: Query<&Inferno>,
    mut foes: Query<Option<&mut InfernoBrand>, With<Unit>>,
) {
    let mut fresh: HashMap<Entity, InfernoBrand> = HashMap::new();
    for strike in strikes.read() {
        let (Ok(Inferno { exposure }), Ok(brand)) =
            (archers.get(strike.attacker), foes.get_mut(strike.target))
        else {
            continue;
        };
        match brand {
            Some(mut brand) => brand.arrows += 1,
            None => {
                let brand = fresh.entry(strike.target).or_insert(InfernoBrand {
                    arrows: 0,
                    exposure: *exposure,
                });
                brand.arrows += 1;
            }
        }
    }
    for (foe, brand) in fresh {
        commands.entity(foe).insert(brand);
    }
}

pub fn hears_the_drums(boost: &UpgradeBoost, buff: Option<&WarCryBuff>) -> bool {
    boost.war_drums && buff.is_none_or(|buff| buff.drums.is_none())
}

fn beat_war_drums(
    mut commands: Commands,
    troops: Query<(Entity, &UpgradeBoost, Option<&WarCryBuff>), With<Unit>>,
) {
    let drums = Cry::lasting(CardId::WarCry.def().values);
    for (entity, boost, buff) in &troops {
        if hears_the_drums(boost, buff) {
            commands
                .entity(entity)
                .entry::<WarCryBuff>()
                .or_default()
                .and_modify(move |mut buff| buff.drums = Some(drums));
        }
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

fn equip_legendary_towers(
    mut commands: Commands,
    balance: Res<Balance>,
    towers: Query<(Entity, &BoardBuilding), (Added<BoardBuilding>, With<TowerGun>)>,
) {
    for (entity, building) in &towers {
        if let Some(fusion) = building.construction.legendary {
            let mut tower = commands.entity(entity);
            equip_legendary(&mut tower, fusion, &balance.constructions.legendaries);
        }
    }
}

fn pierce_the_horizon(
    balance: Res<Balance>,
    mut swings: MessageReader<Swing>,
    spears: Query<(&Team, Option<&LongSpear>), With<HorizonSpear>>,
    targets: Query<(Entity, &Team, &Transform, &Health), With<Unit>>,
    mut strikes: MessageWriter<Strike>,
) {
    let mut hits = Vec::new();
    for swing in swings.read() {
        if attack_style(swing.kind) != AttackStyle::Sweep {
            continue;
        }
        let Ok((team, long_spear)) = spears.get(swing.attacker) else {
            continue;
        };
        let reach = balance.combat(swing.kind).range;
        let swept = long_spear.map_or(reach, |spear| spear.reach.max(reach));
        let enemies = targets
            .iter()
            .filter(|(entity, other, _, health)| {
                *entity != swing.target && are_enemies(*team, **other) && !health.is_dead()
            })
            .map(|(entity, _, transform, _)| (entity, transform.translation.truncate()));
        let half_width = balance.lancer_sweep_half_width;
        let victims = horizon_victims(swing.from, swing.to, swept, half_width, enemies);
        hits.extend(victims.into_iter().map(|victim| Strike {
            attacker: swing.attacker,
            target: victim,
            damage: swing.damage,
        }));
    }
    strikes.write_batch(hits);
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

pub fn strike_back(
    commands: &mut Commands,
    attackers: &mut Query<Defenses, With<Unit>>,
    ledger: &mut HitLedger,
    strike: Strike,
    damage: f32,
) {
    if strike.attacker == strike.target {
        return;
    }
    if let Ok(mut attacker) = attackers.get_mut(strike.attacker) {
        let before = *attacker.health;
        let back = Hit::piercing(damage, DamageOrigin::Reaction);
        let suffered = attacker.suffer(strike.attacker, back, ledger);
        if reflection_kills(before, suffered) {
            commands
                .entity(strike.attacker)
                .insert(LastAttacker(strike.target));
        }
    }
}

pub fn reflect_hits(
    mut commands: Commands,
    mut strikes: MessageReader<Strike>,
    thorns: Query<&Thorns>,
    mut attackers: Query<Defenses, With<Unit>>,
    mut ledger: HitLedger,
) {
    for strike in strikes.read() {
        if let Ok(thorns) = thorns.get(strike.target) {
            let back = reflected(strike.damage, thorns.0);
            strike_back(&mut commands, &mut attackers, &mut ledger, *strike, back);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::doctrine_drill::{
        drill, first_loss, following, near_the_tower, recruit, sturdy_foe,
    };
    use crate::board::doctrines::Doctrine;
    use crate::board::levels::{Specialization, TroopRank};
    use crate::board::refinements::{Refinement, RefinementSlot};
    use crate::board::specializations::KillBonus;
    use crate::board::squads::SquadMember;
    use crate::board::tower_doctrines::HeatedAim;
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
    fn the_drums_reach_the_marked_troop_without_a_lasting_war_cry() {
        let values = CardId::WarCry.def().values;
        let drummed = UpgradeBoost {
            war_drums: true,
            ..UpgradeBoost::default()
        };
        let cast = WarCryBuff {
            cast: Some(Cry::from_values(values)),
            drums: None,
        };
        let lasting = WarCryBuff {
            drums: Some(Cry::lasting(values)),
            ..cast
        };
        assert!(hears_the_drums(&drummed, None));
        assert!(hears_the_drums(&drummed, Some(&cast)));
        assert!(!hears_the_drums(&drummed, Some(&lasting)));
        assert!(!hears_the_drums(&UpgradeBoost::default(), None));
    }

    #[test]
    fn the_fortress_gives_back_a_share_of_the_blow() {
        assert_eq!(reflected(50.0, 0.4), 20.0);
        assert_eq!(reflected(50.0, -1.0), 0.0);
    }

    fn still_sim() -> Sim {
        Sim::with_balance(|b| {
            for kind in [UnitKind::Warrior, UnitKind::Archer, UnitKind::Lancer] {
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
                position: 1,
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

    #[test]
    fn the_horizon_takes_the_line_past_the_usual_sweep_and_only_ahead() {
        let swept = (entity(1), Vec2::new(40.0, 0.0));
        let ahead = (entity(2), Vec2::new(900.0, 10.0));
        let farther = (entity(3), Vec2::new(5000.0, -10.0));
        let behind = (entity(4), Vec2::new(-300.0, 0.0));
        let aside = (entity(5), Vec2::new(900.0, 200.0));
        assert_eq!(
            horizon_victims(
                Vec2::ZERO,
                Vec2::new(30.0, 0.0),
                64.0,
                20.0,
                [swept, ahead, farther, behind, aside]
            ),
            vec![entity(2), entity(3)]
        );
    }

    fn line_wounds(fusion: Option<Fusion>, specialization: Option<Specialization>) -> [f32; 4] {
        let mut sim = still_sim();
        let lancer = sim.spawn_player(UnitKind::Lancer, IVec2::new(10, 10));
        enlist(&mut sim, lancer, fusion);
        if let Some(specialization) = specialization {
            let balance = sim.resource::<Balance>();
            let mut commands = sim.world_mut().commands();
            let mut troop = commands.entity(lancer);
            crate::board::specializations::equip_specialization(
                &mut troop,
                specialization,
                &balance,
            );
            sim.world_mut().flush();
        }
        let tiles = [
            IVec2::new(11, 10),
            IVec2::new(13, 10),
            IVec2::new(24, 10),
            IVec2::new(24, 13),
        ];
        let enemies = tiles.map(|tile| {
            let enemy = sim.spawn_enemy(UnitKind::Warrior, tile);
            sim.edit::<Health>(enemy, |h| *h = Health::full(10_000.0));
            enemy
        });
        let lost = |sim: &Sim, enemy| 10_000.0 - sim.get::<Health>(enemy).current;
        assert!(sim.run_until(5.0, |sim| lost(sim, enemies[0]) > 0.0));
        enemies.map(|enemy| lost(&sim, enemy))
    }

    #[test]
    fn a_lancer_of_the_horizon_strikes_the_whole_line_in_the_direction_of_the_blow() {
        let [blow, second, far, aside] = line_wounds(None, None);
        assert!(blow > 0.0);
        assert_eq!([second, far, aside], [0.0, 0.0, 0.0]);
        let [pierced, second, far, aside] = line_wounds(Some(Fusion::HorizonSpears), None);
        assert_eq!(pierced, blow);
        assert_eq!([second, far, aside], [blow, blow, 0.0]);
    }

    #[test]
    fn the_horizon_and_the_long_spears_never_strike_the_same_enemy_twice() {
        let long = Some(Specialization::LongSpears);
        let [blow, second, far, _] = line_wounds(None, long);
        assert_eq!([second, far], [blow, 0.0]);
        let [pierced, second, far, aside] = line_wounds(Some(Fusion::HorizonSpears), long);
        assert_eq!([pierced, second, far, aside], [blow, blow, blow, 0.0]);
    }

    fn first_tower_volley(legendary: Option<Fusion>) -> usize {
        let mut sim = Sim::with_balance(|b| {
            b.detection_radius = 0.0;
            b.unit_mut(UnitKind::Warrior).speed = 0.0;
        });
        let lot = Lot::new(2, 1);
        let tower = Construction {
            legendary,
            ..Construction::specialized(ConstructionKind::Tower, Specialization::Watchtower)
        };
        sim.world_mut().resource_mut::<Board>().place(lot, tower);
        sim.step();
        let size = sim.resource::<Board>().size();
        let base = crate::core::grid::world_to_tile(crate::board::lot_center(size, lot));
        for offset in [IVec2::new(4, 0), IVec2::new(4, 2), IVec2::new(3, -2)] {
            sim.spawn_enemy(UnitKind::Warrior, base + offset);
        }
        sim.spawn_enemy(UnitKind::Warrior, base + IVec2::new(30, 0));
        assert!(sim.run_until(3.0, |sim| sim.count::<Projectile>() > 0));
        sim.count::<Projectile>()
    }

    #[test]
    fn the_bastille_shoots_every_enemy_in_range_at_once() {
        assert_eq!(first_tower_volley(None), 1);
        assert_eq!(first_tower_volley(Some(Fusion::Bastille)), 3);
    }

    #[test]
    fn the_citadel_doubles_the_squads_in_its_area_after_the_other_troop_bonuses() {
        use crate::board::squads::{fielded_squads, mustered_squad};
        use crate::cards::decrees::{Decree, Decrees};
        use crate::meta::loadout::RunLoadout;
        let inside = Lot::new(1, 1);
        let outside = Lot::new(0, 2);
        let house = Lot::new(1, 0);
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(inside, Construction::new(ConstructionKind::Lancery));
        board.place(outside, Construction::new(ConstructionKind::Barracks));
        board.place(house, Construction::at_level(ConstructionKind::House, 3));
        let decrees = Decrees::with(&[Decree::Recruitment]);
        let loadout = RunLoadout::default();
        let mut balance = Balance::default();
        let size = |board: &Board, lot: Lot, balance: &Balance| {
            mustered_squad(board, lot, &decrees, &loadout, 0, balance).map(|squad| squad.size)
        };
        assert_eq!(size(&board, inside, &balance), Some(7));
        assert_eq!(size(&board, outside, &balance), Some(4));
        assert!(board.transform(house, Fusion::Citadel));
        assert_eq!(size(&board, inside, &balance), Some(14));
        assert_eq!(size(&board, outside, &balance), Some(4));
        assert_eq!(size(&board, house, &balance), None);
        balance.limits.max_allied_troops = 10;
        let fielded: u32 = fielded_squads(&board, &decrees, &loadout, 0, &balance, None)
            .into_iter()
            .map(|fielded| fielded.squad.size)
            .sum();
        assert_eq!(fielded, 10);
    }

    #[test]
    fn a_lot_takes_a_single_legendary() {
        let mut board = Board::new(UVec2::new(3, 3));
        let lot = Lot::new(0, 0);
        board.place(lot, ripe(ConstructionKind::Lancery, Specialization::Charge));
        assert!(board.transform(lot, Fusion::HorizonSpears));
        assert!(!board.transform(lot, Fusion::EternalRain));
        assert_eq!(board.legendary(lot), Some(Fusion::HorizonSpears));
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
            assert_eq!(
                sim.resource::<Hand>().card(0),
                Some(CardId::EternalRain.into())
            );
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
        let mut board = sim.world_mut().resource_mut::<Board>();
        board.place(FIRST, barracks);
        board.place_upgrade(LIGHTHOUSE, crate::board::influence::UpgradeKind::Wall);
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

    fn doctrine_fusion(fusion: Fusion, doctrine: Doctrine) -> Construction {
        Construction {
            legendary: Some(fusion),
            ..following(doctrine, false)
        }
    }

    #[test]
    fn the_flames_of_the_inferno_never_die_and_each_arrow_opens_the_foe_a_bit_more() {
        use crate::units::burning::Burning;
        use crate::units::damage::Vulnerability;
        let mut sim = drill(doctrine_fusion(Fusion::Inferno, Doctrine::Furnace));
        let archer = recruit(&mut sim, UnitKind::Archer, IVec2::new(8, 10));
        let foe = sturdy_foe(&mut sim, IVec2::new(12, 10));
        assert!(sim.run_until(20.0, |sim| {
            sim.has::<InfernoBrand>(foe) && sim.get::<InfernoBrand>(foe).arrows >= 15
        }));
        sim.world_mut().entity_mut(archer).despawn();
        sim.run_secs(1.0);
        let arrows = sim.get::<InfernoBrand>(foe).arrows;
        let expected = 1.0 + 0.25 + 0.1 * (arrows - 1) as f32;
        assert!((sim.get::<Vulnerability>(foe).0 - expected).abs() < 1e-3);
        crate::units::burning::kindle(
            &mut sim.world_mut().commands().entity(foe),
            Burning { remaining: 0.1 },
        );
        sim.run_secs(8.0);
        assert_eq!(sim.get::<Burning>(foe), Burning::ENDLESS);
    }

    #[test]
    fn only_the_archery_of_the_inferno_leaves_flames_that_last() {
        use crate::units::burning::Burning;
        let mut sim = drill(following(Doctrine::Furnace, false));
        let archer = recruit(&mut sim, UnitKind::Archer, IVec2::new(8, 10));
        let foe = sturdy_foe(&mut sim, IVec2::new(12, 10));
        assert!(sim.run_until(8.0, |sim| sim.has::<Burning>(foe)));
        assert!(!sim.has::<InfernoBrand>(foe));
        sim.world_mut().entity_mut(archer).despawn();
        sim.run_secs(6.0);
        assert!(!sim.has::<Burning>(foe));
    }

    fn heat_after_a_new_target(legendary: Option<Fusion>) -> (f32, f32) {
        let mut sim = drill(Construction {
            legendary,
            ..following(Doctrine::HeatedAim, false)
        });
        let spot = near_the_tower(&sim);
        let first = sturdy_foe(&mut sim, spot);
        let heat = |sim: &mut Sim| {
            sim.world_mut()
                .query::<&HeatedAim>()
                .iter(sim.world())
                .map(HeatedAim::built_up)
                .fold(0.0, f32::max)
        };
        sim.run_secs(4.0);
        let before = heat(&mut sim);
        sim.world_mut().entity_mut(first).despawn();
        let second = sturdy_foe(&mut sim, spot);
        first_loss(&mut sim, second);
        (before, heat(&mut sim))
    }

    #[test]
    fn the_storm_eye_keeps_the_heat_when_the_target_changes() {
        let (before, after) = heat_after_a_new_target(Some(Fusion::StormEye));
        assert!(before > 0.1 && after > before);
        let (before, after) = heat_after_a_new_target(None);
        assert!(before > 0.1 && after < before);
    }
}
