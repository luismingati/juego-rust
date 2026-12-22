use bevy::prelude::*;

use crate::board::doctrines::Doctrine;
use crate::board::levels::{MoveRefusal, Specialization};
use crate::board::path_tree::path_tree;
use crate::board::raising::{
    RaiseConstruction, raise_gain, raise_price, raise_refusal, raise_terms, validate_raise,
};
use crate::board::view::{ChooseLotHighlights, LotHighlights, PaintLotHighlights};
use crate::board::{Board, Construction, ConstructionKind, LOT_SIZE, Lot, lot_center};
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::meta::loadout::RunLoadout;
use crate::ui::action_panel::{
    ActionPanel, ActionPanelSet, ActionPressed, OpenPanel, PanelAction, PanelCommand, PanelContent,
    action_panel, close_stale_panel,
};
use crate::ui::move_view::MoveGrab;

pub struct ConstructionPanelPlugin;

impl Plugin for ConstructionPanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_construction_action)
            .add_systems(Startup, spawn_construction_panel)
            .add_systems(
                Update,
                (
                    highlight_open_lot
                        .after(ChooseLotHighlights)
                        .before(PaintLotHighlights),
                    fill_construction_panel.before(ActionPanelSet),
                )
                    .chain()
                    .after(close_stale_panel),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("levels")
        {
            app.add_systems(Update, run_levels_demo);
        }
    }
}

#[derive(Component)]
struct ConstructionPanel;

fn move_action(lot: Lot, price: u32, gold: u32) -> PanelAction {
    PanelAction {
        command: PanelCommand::Move(lot),
        label: format!("Mover ({price})"),
        detail: "Troca de Lote, ou de lugar com outro".to_string(),
        obstacle: (gold < price).then(|| MoveRefusal::NotEnoughGold.text().to_string()),
    }
}

fn raise_action(
    board: &Board,
    lot: Lot,
    gold: u32,
    balance: &Balance,
    loadout: &RunLoadout,
) -> Option<PanelAction> {
    let construction = board.construction(lot)?;
    let raising = &raise_terms(loadout, balance);
    let obstacle = validate_raise(board, lot, gold, raising)
        .err()
        .map(|refusal| refusal.text().to_string());
    Some(match raise_refusal(construction) {
        Some(_) => PanelAction {
            command: PanelCommand::Raise(lot),
            label: "Subir nível".to_string(),
            detail: String::new(),
            obstacle,
        },
        None => PanelAction {
            command: PanelCommand::Raise(lot),
            label: format!("Subir nível ({})", raise_price(construction.level, raising)),
            detail: raise_gain(construction.kind, balance),
            obstacle,
        },
    })
}

pub fn construction_actions(
    board: &Board,
    lot: Lot,
    gold: u32,
    balance: &Balance,
    loadout: &RunLoadout,
) -> Option<PanelContent> {
    let construction = board.construction(lot)?;
    Some(PanelContent {
        title: format!(
            "{} · Nível {}",
            construction.kind.name(),
            construction.level
        ),
        tree: path_tree(construction),
        anchor: lot_center(board.size(), lot) + Vec2::new(LOT_SIZE, LOT_SIZE) / 2.0,
        actions: vec![
            move_action(lot, balance.constructions.move_price, gold),
            raise_action(board, lot, gold, balance, loadout)?,
        ],
        beside: Vec::new(),
    })
}

fn spawn_construction_panel(mut commands: Commands) {
    commands.spawn((
        Name::new("ConstructionPanel"),
        ConstructionPanel,
        action_panel(),
    ));
}

fn highlight_open_lot(open: Res<OpenPanel>, mut highlights: ResMut<LotHighlights>) {
    let Some(lot) = open.construction() else {
        return;
    };
    let wanted = LotHighlights {
        valid: vec![lot],
        hovered: Some(lot),
        ..default()
    };
    if *highlights != wanted {
        *highlights = wanted;
    }
}

fn fill_construction_panel(
    open: Res<OpenPanel>,
    board: Res<Board>,
    treasury: Res<Treasury>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut panel: Single<&mut ActionPanel, With<ConstructionPanel>>,
) {
    let content = open
        .construction()
        .and_then(|lot| construction_actions(&board, lot, treasury.gold, &balance, &loadout));
    panel.set_if_neq(ActionPanel(content));
}

fn press_construction_action(
    pressed: On<ActionPressed>,
    mut open: ResMut<OpenPanel>,
    mut grab: ResMut<MoveGrab>,
    mut raises: MessageWriter<RaiseConstruction>,
) {
    match pressed.0 {
        PanelCommand::Move(lot) => {
            *open = OpenPanel::Closed;
            *grab = MoveGrab {
                from: Some(lot),
                dragging: false,
            };
        }
        PanelCommand::Raise(lot) => {
            raises.write(RaiseConstruction { lot });
        }
        PanelCommand::Buy(_) => {}
    }
}

const DEMO_FRAME: u32 = 30;
const DEMO_GOLD: u32 = 400;

fn run_levels_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut treasury: ResMut<Treasury>,
    mut open: ResMut<OpenPanel>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    let at_level = |construction, level| Construction {
        level,
        ..construction
    };
    let archery = Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows);
    let fortress = Construction {
        legendary: Some(Fusion::IronFortress),
        doctrine: Some(Doctrine::Taunt),
        ..Construction::specialized(ConstructionKind::Barracks, Specialization::RoyalGuard)
    };
    board.place(Lot::new(1, 1), at_level(archery, 4));
    board.place(Lot::new(0, 0), at_level(fortress, 8));
    board.place(
        Lot::new(1, 0),
        Construction::at_level(ConstructionKind::Market, 14),
    );
    board.place(
        Lot::new(0, 2),
        Construction::at_level(ConstructionKind::House, 3),
    );
    treasury.gold = DEMO_GOLD;
    *open = OpenPanel::Construction(Lot::new(1, 1));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::raising::RaiseRefusal;
    use crate::meta::omens::Omen;

    const MOVE_ACTION: usize = 0;
    const RAISE_ACTION: usize = 1;

    const LOT: Lot = Lot::new(1, 1);

    fn actions(construction: Construction, gold: u32) -> Vec<PanelAction> {
        let mut board = Board::default();
        board.place(LOT, construction);
        construction_actions(
            &board,
            LOT,
            gold,
            &Balance::default(),
            &RunLoadout::default(),
        )
        .unwrap()
        .actions
    }

    #[test]
    fn a_ripe_building_shows_both_prices_and_the_gain() {
        let archery =
            Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows);
        let shown = actions(archery, 100);
        assert_eq!(shown[MOVE_ACTION].label, "Mover (15)");
        assert_eq!(shown[RAISE_ACTION].label, "Subir nível (100)");
        assert_eq!(shown[RAISE_ACTION].detail, "+25% de vida e dano das tropas");
        assert!(shown.iter().all(PanelAction::enabled));
        let fourth = actions(
            Construction {
                level: 4,
                ..archery
            },
            100,
        );
        assert_eq!(fourth[RAISE_ACTION].label, "Subir nível (135)");
        assert_eq!(
            fourth[RAISE_ACTION].obstacle.as_deref(),
            Some("Ouro insuficiente")
        );
    }

    #[test]
    fn a_building_that_cannot_rise_explains_why_and_still_moves() {
        let low = actions(Construction::new(ConstructionKind::Tower), 500);
        assert!(low[MOVE_ACTION].enabled());
        assert_eq!(low[RAISE_ACTION].label, "Subir nível");
        assert_eq!(
            low[RAISE_ACTION].obstacle.as_deref(),
            Some(RaiseRefusal::NeedsCard.text())
        );
        let pending = actions(Construction::at_level(ConstructionKind::Tower, 3), 500);
        assert_eq!(
            pending[RAISE_ACTION].obstacle.as_deref(),
            Some(RaiseRefusal::AwaitsSpecialization.text())
        );
    }

    #[test]
    fn in_a_small_realm_the_panel_shows_half_the_price_of_the_level() {
        let mut board = Board::default();
        let tower = Construction::specialized(ConstructionKind::Tower, Specialization::RapidFire);
        board.place(LOT, tower);
        let loadout = RunLoadout {
            omen: Some(Omen::SmallRealm),
            ..RunLoadout::default()
        };
        let panel = construction_actions(&board, LOT, 50, &Balance::default(), &loadout).unwrap();
        assert_eq!(panel.actions[RAISE_ACTION].label, "Subir nível (50)");
        assert!(panel.actions[RAISE_ACTION].enabled());
        let (_, normal) = (panel, actions(tower, 500));
        assert_eq!(normal[RAISE_ACTION].label, "Subir nível (100)");
    }

    #[test]
    fn without_gold_the_move_is_blocked_too() {
        let poor = actions(Construction::new(ConstructionKind::Tower), 14);
        assert!(!poor[MOVE_ACTION].enabled());
    }

    #[test]
    fn a_lot_without_a_building_has_no_panel() {
        let board = Board::default();
        assert_eq!(
            construction_actions(
                &board,
                LOT,
                500,
                &Balance::default(),
                &RunLoadout::default()
            ),
            None
        );
    }
}
