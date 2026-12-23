use bevy::prelude::*;

use crate::board::Board;
use crate::board::demolition::{Demolisher, Refund};
use crate::cards::decrees::Decrees;
use crate::cards::effects::PlayerCards;
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::rounds::battle_report::BattleReport;
use crate::rounds::{BattleEndStep, RunPhase, SpoilsStep};

pub struct ExpiryPlugin;

impl Plugin for ExpiryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnExit(RunPhase::Battle),
            count_battle.in_set(BattleEndStep::Aging),
        )
        .add_systems(
            OnEnter(RunPhase::Spoils),
            expire_ephemerals.in_set(SpoilsStep::Expiry),
        );
    }
}

fn count_battle(
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
    mut cards: ResMut<PlayerCards>,
) {
    board.count_battle();
    decrees.count_battle();
    cards.collection.count_battle();
}

pub fn expire_ephemerals(
    balance: Res<Balance>,
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
    mut cards: ResMut<PlayerCards>,
    mut treasury: ResMut<Treasury>,
    mut report: ResMut<BattleReport>,
    mut demolisher: Demolisher,
) {
    let term = balance.cards.seals.ephemeral_battles;
    for lot in board.expired_lots(term) {
        if let Some(construction) = board.construction(lot) {
            report.keep_departed(lot, construction);
        }
        demolisher.raze(&mut board, &mut treasury, lot, Refund::Nothing);
    }
    decrees.expire(term);
    cards.collection.expire(term);
}
