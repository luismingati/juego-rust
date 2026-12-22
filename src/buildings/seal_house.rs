use bevy::prelude::*;

use crate::cards::reserve::Reserve;
use crate::cards::seals::{Card, Seal, SealRoom, possible_seals};

const HOUSE_SEALS: [Seal; 3] = [Seal::Golden, Seal::Twin, Seal::Rooted];

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SealReserved {
    pub space: usize,
    pub seal: Seal,
}

pub fn seal_options(card: Card, room: SealRoom) -> Vec<Seal> {
    let possible = possible_seals(card.id, room);
    HOUSE_SEALS
        .into_iter()
        .filter(|seal| possible.contains(seal) && card.seal != Some(*seal))
        .collect()
}

pub fn seal_targets(reserve: &Reserve, room: SealRoom) -> Vec<SealReserved> {
    reserve
        .spaces()
        .iter()
        .enumerate()
        .filter_map(|(space, held)| Some((space, (*held)?)))
        .flat_map(|(space, card)| {
            seal_options(card, room)
                .into_iter()
                .map(move |seal| SealReserved { space, seal })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Board, ConstructionKind, Lot};
    use crate::buildings::works::{BuyWork, Work, Works};
    use crate::cards::CardId;
    use crate::cards::reserve::PlayReserved;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::calendar::BossHistory;
    use crate::rounds::run_effects::{RunEffect, RunEffects, Term};

    const FREE: Lot = Lot::new(0, 0);
    const WIDE: SealRoom = SealRoom {
        expansions: 4,
        burnable: 4,
    };

    #[test]
    fn each_card_is_offered_only_the_seals_that_fit_and_that_it_lacks() {
        let options = |card: Card| seal_options(card, WIDE);
        assert_eq!(options(CardId::Barracks.into()), HOUSE_SEALS);
        assert_eq!(
            options(CardId::Forge.into()),
            [Seal::Golden, Seal::Twin],
            "Fincada só cabe em construção"
        );
        assert_eq!(options(CardId::GoldChest.into()), [Seal::Twin]);
        assert!(options(Card::sealed(CardId::GoldChest, Seal::Twin)).is_empty());
        assert!(options(CardId::EternalRain.into()).is_empty());
        assert_eq!(
            options(Card::sealed(CardId::Tower, Seal::Golden)),
            [Seal::Twin, Seal::Rooted]
        );
        assert_eq!(
            options(Card::sealed(CardId::Tower, Seal::Leased)),
            HOUSE_SEALS
        );
    }

    #[test]
    fn an_empty_reserve_or_a_legendary_leaves_nothing_to_seal() {
        assert!(seal_targets(&Reserve::default(), WIDE).is_empty());
        let legendary = Reserve::holding(&[Some(CardId::EternalRain)]);
        assert!(seal_targets(&legendary, WIDE).is_empty());
        let second = Reserve::holding(&[None, Some(CardId::GoldChest)]);
        assert_eq!(
            seal_targets(&second, WIDE),
            [SealReserved {
                space: 1,
                seal: Seal::Twin
            }]
        );
    }

    fn reigning(card: Card) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<BossHistory>().first_fall = Some(15);
        sim.world_mut().resource_mut::<Treasury>().gold = 5_000;
        sim.world_mut()
            .insert_resource(Works::owning(&[(Work::SecondReserve, 1)]));
        sim.world_mut()
            .insert_resource(Reserve::holding(&[None, Some(card)]));
        sim
    }

    fn send(sim: &mut Sim, message: impl Message) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    const fn order(seal: Seal) -> SealReserved {
        SealReserved { space: 1, seal }
    }

    #[test]
    fn a_new_seal_replaces_the_old_one_and_the_card_is_played_with_it() {
        let mut sim = reigning(Card::sealed(CardId::Tower, Seal::Twin));
        send(&mut sim, order(Seal::Rooted));
        assert_eq!(gold(&sim), 4_500);
        assert_eq!(
            sim.resource::<Reserve>().card(1),
            Some(Card::sealed(CardId::Tower, Seal::Rooted))
        );
        send(&mut sim, order(Seal::Golden));
        assert_eq!(gold(&sim), 3_800);
        send(&mut sim, order(Seal::Rooted));
        assert_eq!(gold(&sim), 2_820);
        let play = PlayReserved {
            space: 1,
            lot: Some(FREE),
        };
        send(&mut sim, play);
        let board = sim.resource::<Board>();
        let tower = board.construction(FREE).expect("a Torre jogada");
        assert_eq!((tower.kind, tower.level), (ConstructionKind::Tower, 2));
        assert_eq!(board.seal(FREE), Some(Seal::Rooted));
        let plain = crate::cards::card_price(
            CardId::Tower,
            crate::cards::seals::Landing::Fresh,
            &sim.resource::<crate::core::balance::Balance>().cards,
        );
        assert_eq!(gold(&sim), 2_820 - plain);
    }

    #[test]
    fn a_seal_that_does_not_fit_is_refused_without_charge() {
        let mut sim = reigning(Card::sealed(CardId::Forge, Seal::Golden));
        let before = sim.resource::<Reserve>();
        for order in [
            order(Seal::Rooted),
            order(Seal::Golden),
            order(Seal::Leased),
            SealReserved {
                space: 0,
                seal: Seal::Twin,
            },
        ] {
            send(&mut sim, order);
        }
        send(&mut sim, BuyWork(Work::SealHouse));
        assert_eq!(gold(&sim), 5_000);
        assert_eq!(sim.resource::<Reserve>(), before);
        assert_eq!(sim.resource::<Works>().count(Work::SealHouse), 0);
    }

    #[test]
    fn a_dear_work_doubles_the_price_of_the_next_seal_only() {
        let mut sim = reigning(CardId::Tower.into());
        sim.world_mut()
            .resource_mut::<RunEffects>()
            .grant(RunEffect::DearWork, Term::NextUse);
        sim.step();
        sim.step();
        send(&mut sim, order(Seal::Golden));
        assert_eq!(gold(&sim), 4_000);
        send(&mut sim, order(Seal::Twin));
        assert_eq!(gold(&sim), 3_300);
    }
}
