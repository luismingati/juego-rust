use bevy::prelude::*;

use crate::buildings::{Building, BuildingKind};
use crate::cards::{CardCollection, CardId, CardType, PickOutcome, PityCounter};
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::game::GameSet;
use crate::units::combat::Health;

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

pub fn heal_fraction(health: Health, fraction: f32) -> Health {
    Health {
        current: (health.current + health.max * fraction).min(health.max),
        max: health.max,
    }
}

fn apply_picks(
    mut picks: MessageReader<CardPicked>,
    balance: Res<Balance>,
    mut cards: ResMut<PlayerCards>,
    mut treasury: ResMut<Treasury>,
    mut castles: Query<(&Building, &mut Health)>,
) {
    for CardPicked(card) in picks.read() {
        let outcome = cards.collection.apply_pick(*card, &balance.cards);
        if outcome == PickOutcome::PowerSlotsFull {
            cards.pending_power = Some(*card);
            continue;
        }
        if card.def().card_type != CardType::Boon {
            continue;
        }
        let amount = card.def().values.amount;
        if *card == CardId::GoldChest {
            treasury.gold += amount as u32;
            continue;
        }
        let castle = castles
            .iter_mut()
            .find(|(building, _)| building.kind == BuildingKind::Castle);
        if let Some((_, mut health)) = castle {
            *health = heal_fraction(*health, amount);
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
    use crate::core::sim::Sim;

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
    fn gold_chest_adds_gold_to_the_treasury() {
        let mut sim = Sim::new_run();
        let before = sim.resource::<Treasury>().gold;
        pick(&mut sim, CardId::GoldChest);
        let gained = CardId::GoldChest.def().values.amount as u32;
        assert_eq!(sim.resource::<Treasury>().gold, before + gained);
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
            CardId::Wildfire,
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
