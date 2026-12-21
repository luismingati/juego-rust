use bevy::prelude::*;

use crate::board::levels::Specialization;
use crate::board::raising::{
    RaiseConstruction, RaiseRefusal, raise_gain, raise_price, raise_refusal, validate_raise,
};
use crate::board::view::{ChooseLotHighlights, LotHighlights, PaintLotHighlights};
use crate::board::{Board, Construction, ConstructionKind, LOT_SIZE, Lot, lot_center};
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::ui::action_panel::{
    ActionPanel, ActionPanelSet, ActionPressed, PanelAction, PanelContent, action_panel,
};
use crate::ui::move_view::{MoveGrab, PlanningHands};
use crate::ui::pointer::{PauseInput, WorldInput};

pub struct ConstructionPanelPlugin;

impl Plugin for ConstructionPanelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OpenConstruction>()
            .add_observer(press_construction_action)
            .add_systems(Startup, spawn_construction_panel)
            .add_systems(
                Update,
                close_with_cancel.before(WorldInput).before(PauseInput),
            )
            .add_systems(
                Update,
                (
                    close_stale_panel,
                    highlight_open_lot
                        .after(ChooseLotHighlights)
                        .before(PaintLotHighlights),
                    fill_construction_panel.before(ActionPanelSet),
                )
                    .chain()
                    .after(WorldInput),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("levels")
        {
            app.add_systems(Update, run_levels_demo);
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenConstruction(pub Option<Lot>);

#[derive(Component)]
struct ConstructionPanel;

const MOVE_ACTION: usize = 0;
const RAISE_ACTION: usize = 1;

fn move_action(price: u32, gold: u32) -> PanelAction {
    PanelAction {
        label: format!("Mover ({price})"),
        detail: "Troca de Lote, ou de lugar com outro".to_string(),
        obstacle: (gold < price).then(|| RaiseRefusal::NotEnoughGold.text().to_string()),
    }
}

fn raise_action(board: &Board, lot: Lot, gold: u32, balance: &Balance) -> Option<PanelAction> {
    let construction = board.construction(lot)?;
    let raising = &balance.constructions.raising;
    let obstacle = validate_raise(board, lot, gold, raising)
        .err()
        .map(|refusal| refusal.text().to_string());
    Some(match raise_refusal(construction) {
        Some(_) => PanelAction {
            label: "Subir nível".to_string(),
            detail: String::new(),
            obstacle,
        },
        None => PanelAction {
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
) -> Option<PanelContent> {
    let construction = board.construction(lot)?;
    Some(PanelContent {
        title: format!(
            "{} · Nível {}",
            construction.kind.name(),
            construction.level
        ),
        anchor: lot_center(board.size(), lot) + Vec2::new(LOT_SIZE, LOT_SIZE) / 2.0,
        actions: vec![
            move_action(balance.constructions.move_price, gold),
            raise_action(board, lot, gold, balance)?,
        ],
    })
}

fn spawn_construction_panel(mut commands: Commands) {
    commands.spawn((
        Name::new("ConstructionPanel"),
        ConstructionPanel,
        action_panel(),
    ));
}

fn close_with_cancel(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut open: ResMut<OpenConstruction>,
) {
    if open.0.is_none() {
        return;
    }
    if keys.clear_just_pressed(KeyCode::Escape) | mouse.clear_just_pressed(MouseButton::Right) {
        open.0 = None;
    }
}

fn close_stale_panel(hands: PlanningHands, mut open: ResMut<OpenConstruction>) {
    let Some(lot) = open.0 else {
        return;
    };
    if !hands.free() || hands.board.construction(lot).is_none() {
        open.0 = None;
    }
}

fn highlight_open_lot(open: Res<OpenConstruction>, mut highlights: ResMut<LotHighlights>) {
    let Some(lot) = open.0 else {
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
    open: Res<OpenConstruction>,
    board: Res<Board>,
    treasury: Res<Treasury>,
    balance: Res<Balance>,
    mut panel: Single<&mut ActionPanel, With<ConstructionPanel>>,
) {
    let content = open
        .0
        .and_then(|lot| construction_actions(&board, lot, treasury.gold, &balance));
    panel.set_if_neq(ActionPanel(content));
}

fn press_construction_action(
    pressed: On<ActionPressed>,
    panels: Query<(), With<ConstructionPanel>>,
    mut open: ResMut<OpenConstruction>,
    mut grab: ResMut<MoveGrab>,
    mut raises: MessageWriter<RaiseConstruction>,
) {
    let Some(lot) = open.0.filter(|_| panels.contains(pressed.panel)) else {
        return;
    };
    match pressed.index {
        MOVE_ACTION => {
            open.0 = None;
            *grab = MoveGrab {
                from: Some(lot),
                dragging: false,
            };
        }
        RAISE_ACTION => {
            raises.write(RaiseConstruction { lot });
        }
        _ => {}
    }
}

const DEMO_FRAME: u32 = 30;
const DEMO_GOLD: u32 = 400;

fn run_levels_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut treasury: ResMut<Treasury>,
    mut open: ResMut<OpenConstruction>,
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
    open.0 = Some(Lot::new(1, 1));
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOT: Lot = Lot::new(1, 1);

    fn actions(construction: Construction, gold: u32) -> Vec<PanelAction> {
        let mut board = Board::default();
        board.place(LOT, construction);
        construction_actions(&board, LOT, gold, &Balance::default())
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
        assert_eq!(fourth[RAISE_ACTION].label, "Subir nível (150)");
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
    fn without_gold_the_move_is_blocked_too() {
        let poor = actions(Construction::new(ConstructionKind::Tower), 14);
        assert!(!poor[MOVE_ACTION].enabled());
    }

    #[test]
    fn a_lot_without_a_building_has_no_panel() {
        let board = Board::default();
        assert_eq!(
            construction_actions(&board, LOT, 500, &Balance::default()),
            None
        );
    }
}
