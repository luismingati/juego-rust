use bevy::prelude::*;

use crate::balance::Balance;
use crate::buildings::{Building, BuildingKind};
use crate::cards::{CardCollection, CardId, CardType, PickOutcome, PityCounter};
use crate::combat::Health;
use crate::economy::{ResourceKind, Stockpile};
use crate::game::GameSet;
use crate::grid::{Grid, tile_center, world_to_tile};
use crate::units::{UnitKind, spawn_player_unit};
use crate::unlocks::{Unlock, Unlocks};

pub struct CardEffectsPlugin;

impl Plugin for CardEffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<CardPicked>()
            .add_message::<PowerReplaced>()
            .add_systems(Startup, init_player_cards)
            .add_systems(
                FixedUpdate,
                (apply_picks, apply_power_replacements)
                    .chain()
                    .in_set(GameSet::Orders),
            );
    }
}

#[derive(Resource, Clone, Debug)]
pub struct PlayerCards {
    pub collection: CardCollection,
    pub pity: PityCounter,
    pub free_reroll_used: bool,
    pub pending_power: Option<CardId>,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardPicked(pub CardId);

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerReplaced {
    pub slot: usize,
}

pub fn init_player_cards(mut commands: Commands, balance: Res<Balance>) {
    commands.insert_resource(PlayerCards {
        collection: CardCollection::default(),
        pity: PityCounter::new(&balance.cards),
        free_reroll_used: false,
        pending_power: None,
    });
}

pub fn unlock_for(card: CardId) -> Option<Unlock> {
    match card {
        CardId::Lancers => Some(Unlock::Lancers),
        CardId::Archery => Some(Unlock::Archery),
        CardId::Monastery => Some(Unlock::Monastery),
        _ => None,
    }
}

pub fn boon_resource(card: CardId) -> Option<ResourceKind> {
    match card {
        CardId::WoodShipment => Some(ResourceKind::Wood),
        CardId::GoldChest => Some(ResourceKind::Gold),
        CardId::Feast => Some(ResourceKind::Meat),
        _ => None,
    }
}

pub fn heal_fraction(health: Health, fraction: f32) -> Health {
    Health {
        current: (health.current + health.max * fraction).min(health.max),
        max: health.max,
    }
}

fn apply_picks(
    mut commands: Commands,
    mut picks: MessageReader<CardPicked>,
    balance: Res<Balance>,
    mut cards: ResMut<PlayerCards>,
    mut unlocks: ResMut<Unlocks>,
    mut stock: ResMut<Stockpile>,
    grid: Res<Grid>,
    mut castles: Query<(&Building, &Transform, &mut Health)>,
) {
    for CardPicked(card) in picks.read() {
        let outcome = cards.collection.apply_pick(*card, &balance.cards);
        if outcome == PickOutcome::PowerSlotsFull {
            cards.pending_power = Some(*card);
            continue;
        }
        if card.def().card_type != CardType::Boon {
            if let Some(unlock) = unlock_for(*card) {
                unlocks.unlock(unlock);
            }
            continue;
        }
        let amount = card.def().values.amount;
        if let Some(kind) = boon_resource(*card) {
            stock.add(kind, amount as u32);
            continue;
        }
        let castle = castles
            .iter_mut()
            .find(|(building, _, _)| building.kind == BuildingKind::Castle);
        let Some((_, castle_transform, mut health)) = castle else {
            continue;
        };
        match card {
            CardId::CastleRepair | CardId::Restoration => {
                *health = heal_fraction(*health, amount);
            }
            CardId::NewSettlers => {
                let near = world_to_tile(castle_transform.translation.truncate());
                for _ in 0..amount as usize {
                    let tile = grid.nearest_free(near + IVec2::new(0, -2)).unwrap_or(near);
                    spawn_player_unit(&mut commands, UnitKind::Pawn, tile_center(tile));
                }
            }
            _ => {}
        }
    }
}

fn apply_power_replacements(
    mut replacements: MessageReader<PowerReplaced>,
    mut cards: ResMut<PlayerCards>,
) {
    for PowerReplaced { slot } in replacements.read() {
        let Some(card) = cards.pending_power.take() else {
            continue;
        };
        cards.collection.replace_power(*slot, card);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Sim;

    fn pick(sim: &mut Sim, card: CardId) {
        sim.world_mut().write_message(CardPicked(card));
        sim.step();
    }

    #[test]
    fn heal_fraction_caps_at_max() {
        let health = Health {
            current: 90.0,
            max: 100.0,
        };
        assert_eq!(heal_fraction(health, 0.3).current, 100.0);
        let low = Health {
            current: 10.0,
            max: 100.0,
        };
        assert_eq!(heal_fraction(low, 0.3).current, 40.0);
    }

    #[test]
    fn unlock_card_unlocks_archery() {
        let mut sim = Sim::new_run();
        assert!(!sim.resource::<Unlocks>().is_unlocked(Unlock::Archery));
        pick(&mut sim, CardId::Archery);
        assert!(sim.resource::<Unlocks>().is_unlocked(Unlock::Archery));
        assert!(
            sim.resource::<PlayerCards>()
                .collection
                .has_unlock(CardId::Archery)
        );
    }

    #[test]
    fn resource_boons_add_to_stockpile() {
        let mut sim = Sim::new_run();
        let before = sim.resource::<Stockpile>().get(ResourceKind::Gold);
        pick(&mut sim, CardId::GoldChest);
        let gained = CardId::GoldChest.def().values.amount as u32;
        assert_eq!(
            sim.resource::<Stockpile>().get(ResourceKind::Gold),
            before + gained
        );
    }

    #[test]
    fn new_settlers_adds_two_pawns() {
        let mut sim = Sim::new_run();
        let before = sim.count::<crate::units::Unit>();
        pick(&mut sim, CardId::NewSettlers);
        sim.step();
        assert_eq!(sim.count::<crate::units::Unit>(), before + 2);
    }

    #[test]
    fn castle_repair_heals_castle() {
        let mut sim = Sim::new_run();
        let castle = sim
            .world_mut()
            .query::<(Entity, &Building)>()
            .iter(sim.app.world())
            .find(|(_, b)| b.kind == BuildingKind::Castle)
            .map(|(e, _)| e)
            .unwrap();
        sim.edit::<Health>(castle, |h| h.current = h.max * 0.5);
        pick(&mut sim, CardId::CastleRepair);
        let health = sim.get::<Health>(castle);
        assert!((health.current - health.max * 0.8).abs() < 1e-3);
        pick(&mut sim, CardId::Restoration);
        let health = sim.get::<Health>(castle);
        assert_eq!(health.current, health.max);
    }

    #[test]
    fn fifth_power_waits_for_replacement() {
        let mut sim = Sim::new_run();
        for card in [
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::Harvest,
            CardId::DivineHeal,
            CardId::Explosion,
        ] {
            pick(&mut sim, card);
        }
        assert_eq!(
            sim.resource::<PlayerCards>().pending_power,
            Some(CardId::Explosion)
        );
        sim.world_mut().write_message(PowerReplaced { slot: 0 });
        sim.step();
        let cards = sim.resource::<PlayerCards>();
        assert_eq!(cards.pending_power, None);
        assert_eq!(cards.collection.powers()[0].card, CardId::Explosion);
    }
}
