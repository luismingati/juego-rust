use bevy::prelude::*;

use crate::board::Board;
use crate::board::demolition::{Demolisher, Refund};
use crate::cards::decrees::Decrees;
use crate::cards::effects::PlayerCards;
use crate::cards::growth::grow_royal_bank;
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::rounds::battle_report::BattleReport;
use crate::rounds::{RunPhase, begin_spoils};

pub struct ExpiryPlugin;

impl Plugin for ExpiryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(RunPhase::Battle), count_battle)
            .add_systems(
                OnEnter(RunPhase::Spoils),
                expire_ephemerals.after(begin_spoils).after(grow_royal_bank),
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
