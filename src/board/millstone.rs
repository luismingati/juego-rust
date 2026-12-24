use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::board::influence::{
    UpgradeBalance, UpgradeBoost, UpgradeKind, copied_lot, effective_upgrades,
};
use crate::board::multipliers::{RunSources, RunState, fielded_boost};
use crate::board::squads::SquadMember;
use crate::board::{Board, ConstructionKind, Lot};
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::units::battle_cry::{BattleCry, FormationStep};
use crate::units::burst::{Burst, spawn_burst};
use crate::units::combat::Health;

pub struct MillstonePlugin;

impl Plugin for MillstonePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<TroopGround>().add_systems(
            FixedUpdate,
            grind_troops.in_set(GameSet::Ai).after(FormationStep),
        );
    }
}

pub struct MillstoneViewPlugin;

impl Plugin for MillstoneViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show_ground_troops);
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct TroopGround {
    pub troop: Entity,
    pub position: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sacrifice {
    pub millstone: Lot,
    pub squad: Lot,
}

pub fn millstone_damage(ground: u32, balance: &UpgradeBalance) -> f32 {
    ground as f32 * balance.millstone_damage_per_troop
}

pub fn has_tower(board: &Board) -> bool {
    board
        .constructions()
        .any(|(_, construction)| construction.kind == ConstructionKind::Tower)
}

pub fn sacrifices(board: &Board) -> Vec<Sacrifice> {
    effective_upgrades(board)
        .filter(|(_, placed)| placed.kind == UpgradeKind::Millstone)
        .filter_map(|(origin, _)| Some((origin, copied_lot(board, origin)?)))
        .flat_map(|(origin, millstone)| {
            let reached: Vec<(Lot, ConstructionKind)> = UpgradeKind::Millstone
                .area(origin, board.size())
                .into_iter()
                .filter_map(|lot| Some((lot, board.construction(lot)?.kind)))
                .collect();
            let feeds = reached
                .iter()
                .any(|(_, kind)| *kind == ConstructionKind::Tower);
            reached
                .into_iter()
                .filter(move |(_, kind)| feeds && kind.troop().is_some())
                .map(move |(squad, _)| Sacrifice { millstone, squad })
        })
        .collect()
}

pub fn grind_troops(
    mut cries: MessageReader<BattleCry>,
    mut board: ResMut<Board>,
    mut troops: Query<(Entity, &SquadMember, &Transform, &mut Health)>,
    mut boosts: Query<(&SquadMember, &mut UpgradeBoost)>,
    run: RunState,
    balance: Res<Balance>,
    mut ground: MessageWriter<TroopGround>,
) {
    if cries.read().count() == 0 {
        return;
    }
    let offered = sacrifices(&board);
    if offered.is_empty() {
        return;
    }
    let weaker = troop_damage(&board, run.sources(), &balance);
    let mut ranks: BTreeMap<Lot, Vec<(Entity, Vec2)>> = BTreeMap::new();
    for (entity, member, transform, health) in &troops {
        if !health.is_dead() {
            let position = transform.translation.truncate();
            ranks
                .entry(member.lot)
                .or_default()
                .push((entity, position));
        }
    }
    for rank in ranks.values_mut() {
        rank.sort_by(|a, b| b.1.x.total_cmp(&a.1.x).then(a.0.cmp(&b.0)));
    }
    for Sacrifice { millstone, squad } in offered {
        let last = ranks
            .get_mut(&squad)
            .filter(|rank| rank.len() > 1)
            .and_then(Vec::pop);
        let Some((troop, position)) = last else {
            continue;
        };
        if let Ok((.., mut health)) = troops.get_mut(troop) {
            health.current = 0.0;
        }
        board.feed_upgrade(millstone, 1);
        ground.write(TroopGround { troop, position });
    }
    let stronger = troop_damage(&board, run.sources(), &balance);
    for (member, mut boost) in &mut boosts {
        if let (Some(before), Some(after)) = (weaker.get(&member.lot), stronger.get(&member.lot)) {
            boost.damage += after - before;
        }
    }
}

fn troop_damage(board: &Board, run: RunSources, balance: &Balance) -> BTreeMap<Lot, f32> {
    if !board.has_legendary(Fusion::BoneEngine) {
        return BTreeMap::new();
    }
    board
        .constructions()
        .filter(|(_, construction)| construction.kind.troop().is_some())
        .map(|(lot, _)| (lot, fielded_boost(board, lot, run, balance).damage))
        .collect()
}

const GROUND_BURST: Burst = Burst {
    name: "TroopGround",
    path: "tiny_swords/Particle FX/Explosion_02.png",
    frame: 192,
    frames: 10,
    fps: 16.0,
    scale: 0.7,
    tint: Color::srgb(0.8, 0.5, 1.0),
    lift: 20.0,
};

fn show_ground_troops(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut ground: MessageReader<TroopGround>,
) {
    for troop in ground.read() {
        spawn_burst(
            &mut commands,
            &asset_server,
            &mut layouts,
            GROUND_BURST,
            troop.position,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::doctrine_drill::following;
    use crate::board::doctrines::Doctrine;
    use crate::board::influence::boosted_tower;
    use crate::board::levels::MoveConstruction;
    use crate::board::{BoardBuilding, Construction};
    use crate::cards::CardId;
    use crate::cards::decrees::{Decree, Decrees};
    use crate::cards::effects::PlayerCards;
    use crate::cards::faction::days::{end_battle, next_day};
    use crate::cards::powers::drill::{take_copies, use_power};
    use crate::core::sim::Sim;
    use crate::rounds::StartBattle;
    use crate::rounds::embargo::Embargo;
    use crate::rounds::embargo_drill::impose;
    use crate::rounds::enemy_choice::FactionReward;
    use crate::units::decree_effects::BloodPactTally;

    const MILL: Lot = Lot::new(1, 1);
    const TOWER: Lot = Lot::new(1, 2);
    const BARRACKS: Lot = Lot::new(0, 1);
    const ARCHERY: Lot = Lot::new(1, 0);

    fn yard(tower: bool) -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(MILL, UpgradeKind::Millstone);
        board.place(BARRACKS, Construction::new(ConstructionKind::Barracks));
        board.place(ARCHERY, Construction::new(ConstructionKind::Archery));
        if tower {
            board.place(TOWER, Construction::new(ConstructionKind::Tower));
        }
        board
    }

    fn planning(board: Board, decrees: &[Decree]) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.close_the_court();
        *sim.world_mut().resource_mut::<Board>() = board;
        sim.world_mut().insert_resource(Decrees::with(decrees));
        sim.step();
        sim
    }

    fn cry(sim: &mut Sim) {
        sim.world_mut().write_message(StartBattle);
        assert!(sim.run_until(20.0, |sim| {
            !sim.world().resource::<Messages<BattleCry>>().is_empty()
        }));
        sim.step();
    }

    fn squad(sim: &mut Sim, lot: Lot) -> usize {
        sim.world_mut()
            .query::<&SquadMember>()
            .iter(sim.world())
            .filter(|member| member.lot == lot)
            .count()
    }

    fn ground(sim: &Sim, lot: Lot) -> u32 {
        sim.resource::<Board>()
            .placed_upgrade(lot)
            .expect("Moenda")
            .growth
    }

    fn tower_bonus(sim: &mut Sim) -> f32 {
        sim.world_mut()
            .query::<(&BoardBuilding, &UpgradeBoost)>()
            .iter(sim.world())
            .find(|(building, _)| building.lot == TOWER)
            .map_or(0.0, |(_, boost)| boost.tower_damage)
    }

    #[test]
    fn the_cry_takes_one_troop_of_each_squad_and_the_tower_grows() {
        let mut sim = planning(yard(true), &[Decree::BloodPact]);
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        let before = [squad(&mut sim, BARRACKS), squad(&mut sim, ARCHERY)];
        assert!(before.iter().all(|size| *size > 1));
        cry(&mut sim);
        let after = [squad(&mut sim, BARRACKS), squad(&mut sim, ARCHERY)];
        assert_eq!(after, before.map(|size| size - 1));
        assert_eq!(ground(&sim, MILL), 2);
        sim.step();
        assert!((tower_bonus(&mut sim) - 0.04).abs() < 1e-6);
        assert_eq!(sim.resource::<BloodPactTally>().allied_deaths, 2);
    }

    #[test]
    fn a_troop_taken_by_the_cry_does_not_come_back_by_the_divine_heal() {
        let mut sim = planning(yard(true), &[]);
        for _ in 0..20 {
            let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
            cards.collection.take_power(CardId::DivineHeal, 4);
        }
        cry(&mut sim);
        let after = [squad(&mut sim, BARRACKS), squad(&mut sim, ARCHERY)];
        use_power(&mut sim, 0, None);
        sim.step();
        let healed = [squad(&mut sim, BARRACKS), squad(&mut sim, ARCHERY)];
        assert_eq!(healed, after);
    }

    fn called_back_after(board: Board, secs: f32) -> (usize, usize) {
        let mut sim = planning(board, &[]);
        take_copies(&mut sim, CardId::DivineHeal, 20);
        cry(&mut sim);
        sim.run_secs(secs);
        let left = squad(&mut sim, BARRACKS);
        use_power(&mut sim, 0, None);
        sim.step();
        (left, squad(&mut sim, BARRACKS))
    }

    #[test]
    fn a_troop_taken_by_the_cry_that_held_its_last_breath_does_not_come_back_either() {
        let mut board = yard(true);
        board.place(BARRACKS, following(Doctrine::LastBreath, false));
        let (gasping, _) = called_back_after(board.clone(), 0.0);
        let (left, healed) = called_back_after(board, 3.5);
        assert_eq!(left, gasping - 1);
        assert_eq!(healed, left);
    }

    #[test]
    fn a_troop_taken_by_the_cry_and_raised_by_the_graveyard_comes_back_if_it_falls_in_the_fight() {
        let mut board = yard(true);
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        let mut sim = planning(board, &[]);
        take_copies(&mut sim, CardId::DivineHeal, 20);
        cry(&mut sim);
        let raised: Vec<Entity> = sim
            .world_mut()
            .query::<(Entity, &SquadMember, &UpgradeBoost)>()
            .iter(sim.world())
            .filter(|(_, member, boost)| member.lot == BARRACKS && boost.revives == 0)
            .map(|(troop, ..)| troop)
            .collect();
        assert_eq!(raised.len(), 1);
        let before = squad(&mut sim, BARRACKS);
        sim.edit::<Health>(raised[0], |health| health.current = 0.0);
        sim.step();
        assert_eq!(squad(&mut sim, BARRACKS), before - 1);
        use_power(&mut sim, 0, None);
        sim.step();
        assert_eq!(squad(&mut sim, BARRACKS), before);
    }

    #[test]
    fn without_a_tower_nobody_is_taken() {
        let mut sim = planning(yard(false), &[]);
        cry(&mut sim);
        assert_eq!(ground(&sim, MILL), 0);
        assert!(sacrifices(&yard(false)).is_empty());
    }

    #[test]
    fn a_silent_squad_has_nobody_to_give_and_a_mute_tower_keeps_its_growth() {
        let flank = Lot::new(2, 1);
        let mut board = yard(true);
        board.place(flank, Construction::new(ConstructionKind::Barracks));
        let mut sim = planning(board.clone(), &[]);
        impose(&mut sim, Embargo::ClosedFlank);
        cry(&mut sim);
        assert_eq!(squad(&mut sim, flank), 0);
        assert_eq!(ground(&sim, MILL), 2);

        board.feed_upgrade(MILL, 5);
        let mut sim = planning(board, &[]);
        impose(&mut sim, Embargo::MuteTowers);
        sim.step();
        assert!((tower_bonus(&mut sim) - 0.1).abs() < 1e-6);
        cry(&mut sim);
        sim.step();
        assert_eq!(ground(&sim, MILL), 8);
        assert!((tower_bonus(&mut sim) - 0.16).abs() < 1e-6);
    }

    #[test]
    fn a_lonely_troop_is_spared_even_by_two_millstones() {
        let mut board = yard(true);
        board.place(
            Lot::new(1, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Millstone);
        board.place_upgrade(Lot::new(2, 0), UpgradeKind::Millstone);
        board.place(Lot::new(2, 1), Construction::new(ConstructionKind::Tower));
        board.place(BARRACKS, Construction::new(ConstructionKind::Tower));
        assert_eq!(
            sacrifices(&board),
            [Lot::new(0, 0), Lot::new(2, 0)].map(|millstone| Sacrifice {
                millstone,
                squad: ARCHERY
            })
        );
        let mut sim = planning(board, &[]);
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        let size = squad(&mut sim, ARCHERY);
        let extra: Vec<Entity> = sim
            .world_mut()
            .query::<(Entity, &SquadMember)>()
            .iter(sim.world())
            .filter(|(_, member)| member.lot == ARCHERY)
            .map(|(entity, _)| entity)
            .skip(1)
            .collect();
        assert_eq!(extra.len(), size - 1);
        for troop in extra {
            sim.world_mut().despawn(troop);
        }
        cry(&mut sim);
        assert_eq!(squad(&mut sim, ARCHERY), 1);
        assert_eq!(
            ground(&sim, Lot::new(0, 0)) + ground(&sim, Lot::new(2, 0)),
            0
        );
    }

    #[test]
    fn the_growth_survives_the_night_and_follows_the_millstone() {
        let to = Lot::new(2, 2);
        let mut board = yard(true);
        board.place(to, Construction::new(ConstructionKind::House));
        let mut sim = planning(board, &[]);
        cry(&mut sim);
        end_battle(&mut sim);
        next_day(&mut sim, FactionReward::Nothing);
        assert_eq!(ground(&sim, MILL), 2);
        sim.world_mut()
            .write_message(MoveConstruction { from: to, to: MILL });
        sim.step();
        sim.step();
        assert_eq!(ground(&sim, to), 2);
        assert!((tower_bonus(&mut sim) - 0.04).abs() < 1e-6);
    }

    #[test]
    fn a_mirror_repeats_the_damage_and_feeds_the_copied_millstone() {
        let mut board = Board::new(UVec2::new(4, 3));
        board.place_upgrade(MILL, UpgradeKind::Millstone);
        board.place_upgrade(Lot::new(2, 1), UpgradeKind::Mirror);
        board.place(TOWER, Construction::new(ConstructionKind::Tower));
        board.place(Lot::new(2, 2), Construction::new(ConstructionKind::Tower));
        board.place(BARRACKS, Construction::new(ConstructionKind::Barracks));
        board.place(
            Lot::new(3, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        let squads: Vec<Sacrifice> = sacrifices(&board);
        assert_eq!(
            squads,
            [BARRACKS, Lot::new(3, 1)].map(|squad| Sacrifice {
                millstone: MILL,
                squad
            })
        );
        board.feed_upgrade(MILL, 10);
        let balance = Balance::default();
        for tower in [TOWER, Lot::new(2, 2)] {
            let boost = fielded_boost(&board, tower, (&Decrees::default()).into(), &balance);
            let shot = boosted_tower(balance.tower_attack, Some(&boost));
            assert!((shot.damage - balance.tower_attack.damage * 1.2).abs() < 1e-3);
        }
    }

    #[test]
    fn a_courtyard_doubles_the_damage_and_not_the_troops_taken() {
        let mut board = yard(true);
        board.feed_upgrade(MILL, 10);
        let balance = Balance::default();
        let given = |board: &Board| {
            fielded_boost(board, TOWER, (&Decrees::default()).into(), &balance).tower_damage
        };
        assert!((given(&board) - 0.2).abs() < 1e-6);
        board.place(Lot::new(2, 1), Construction::new(ConstructionKind::Lancery));
        assert!((given(&board) - 0.4).abs() < 1e-6);
        assert_eq!(sacrifices(&board).len(), 3);
        assert_eq!(
            board.placed_upgrade(MILL).map(|placed| placed.growth),
            Some(10)
        );
    }

    #[test]
    fn a_battle_inside_the_courtyard_takes_the_same_troops_and_doubles_the_bonus() {
        let fought = [ConstructionKind::Barracks, ConstructionKind::Lancery].map(|fourth| {
            let mut board = yard(true);
            board.place(Lot::new(2, 1), Construction::new(fourth));
            let mut sim = planning(board, &[]);
            cry(&mut sim);
            sim.step();
            (ground(&sim, MILL), tower_bonus(&mut sim))
        });
        assert_eq!(fought.map(|(growth, _)| growth), [3, 3]);
        assert!((fought[0].1 - 0.06).abs() < 1e-6);
        assert!((fought[1].1 - 0.12).abs() < 1e-6);
    }

    #[test]
    fn the_great_work_enlarges_the_growth_only_for_towers() {
        let mut board = yard(true);
        board.feed_upgrade(MILL, 10);
        let balance = Balance::default();
        let decrees = Decrees::with(&[Decree::GreatWork]);
        let boost = |lot| fielded_boost(&board, lot, (&decrees).into(), &balance);
        assert!((boost(TOWER).tower_damage - 0.3).abs() < 1e-6);
        assert_eq!(boost(BARRACKS).damage, 0.0);
    }
}
