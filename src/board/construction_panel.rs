use bevy::prelude::*;

use crate::board::demolition::{Demolish, Refund, validate_demolition};
use crate::board::doctrines::Doctrine;
use crate::board::influence::UpgradeKind;
use crate::board::levels::{MoveRefusal, Specialization};
use crate::board::path_tree::path_tree;
use crate::board::raising::{
    RaiseConstruction, raise_gain, raise_price, raise_refusal, raise_terms, validate_raise,
};
use crate::board::view::{ChooseLotHighlights, LotHighlights, PaintLotHighlights};
use crate::board::{Board, Construction, ConstructionKind, LOT_SIZE, Lot, LotContent, lot_center};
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
        app.init_resource::<DemolishPrompt>()
            .add_observer(press_construction_action)
            .add_systems(Startup, spawn_construction_panel)
            .add_systems(
                Update,
                (
                    highlight_open_lot
                        .after(ChooseLotHighlights)
                        .before(PaintLotHighlights),
                    forget_demolish_prompt,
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
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("demolish")
        {
            app.add_systems(Update, run_demolish_demo);
        }
    }
}

#[derive(Component)]
struct ConstructionPanel;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DemolishPrompt(pub Option<Lot>);

fn forget_demolish_prompt(open: Res<OpenPanel>, mut prompt: ResMut<DemolishPrompt>) {
    if prompt.0.is_some() && prompt.0 != open.lot() {
        prompt.0 = None;
    }
}

fn move_obstacle(board: &Board, lot: Lot, price: u32, gold: u32) -> Option<MoveRefusal> {
    if board.is_rooted(lot) {
        Some(MoveRefusal::Rooted)
    } else {
        (gold < price).then_some(MoveRefusal::NotEnoughGold)
    }
}

fn sealed_title(board: &Board, lot: Lot, title: String, balance: &Balance) -> String {
    let record = board.record(lot);
    match record.seal {
        Some(seal) => format!(
            "{title} · {}: {}",
            seal.name(),
            seal.note(record.battles, &balance.cards.seals)
        ),
        None => title,
    }
}

fn move_action(board: &Board, lot: Lot, price: u32, gold: u32) -> PanelAction {
    PanelAction {
        command: PanelCommand::Move(lot),
        label: format!("Mover ({price})"),
        detail: "Troca de Lote, ou de lugar com outro".to_string(),
        obstacle: move_obstacle(board, lot, price, gold).map(|refusal| refusal.text().to_string()),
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

fn demolish_action(board: &Board, lot: Lot, confirming: bool, balance: &Balance) -> PanelAction {
    let refund = Refund::Share.of(board.record(lot).paid, &balance.board.demolition);
    PanelAction {
        command: PanelCommand::Demolish(lot),
        label: match confirming {
            true => format!("Confirmar demolição (+{refund})"),
            false => format!("Demolir (+{refund})"),
        },
        detail: match confirming {
            true => "Clique de novo para demolir de vez".to_string(),
            false => format!("Libera o Lote e devolve {refund} de ouro"),
        },
        obstacle: validate_demolition(board, lot)
            .err()
            .map(|refusal| refusal.text().to_string()),
    }
}

pub fn lot_actions(
    board: &Board,
    lot: Lot,
    gold: u32,
    confirming: bool,
    balance: &Balance,
    loadout: &RunLoadout,
) -> Option<PanelContent> {
    let demolish = demolish_action(board, lot, confirming, balance);
    let anchor = lot_center(board.size(), lot) + Vec2::new(LOT_SIZE, LOT_SIZE) / 2.0;
    match board.content(lot)? {
        LotContent::Construction(construction) => Some(PanelContent {
            title: sealed_title(
                board,
                lot,
                format!(
                    "{} · Nível {}",
                    construction.kind.name(),
                    construction.level
                ),
                balance,
            ),
            tree: path_tree(construction),
            anchor,
            actions: vec![
                move_action(board, lot, balance.constructions.move_price, gold),
                raise_action(board, lot, gold, balance, loadout)?,
                demolish,
            ],
            beside: Vec::new(),
        }),
        LotContent::Upgrade(placed) => Some(PanelContent {
            title: sealed_title(
                board,
                lot,
                placed
                    .legendary
                    .map_or(placed.kind.name(), Fusion::name)
                    .to_string(),
                balance,
            ),
            tree: Vec::new(),
            anchor,
            actions: vec![demolish],
            beside: Vec::new(),
        }),
    }
}

fn spawn_construction_panel(mut commands: Commands) {
    commands.spawn((
        Name::new("ConstructionPanel"),
        ConstructionPanel,
        action_panel(),
    ));
}

fn highlight_open_lot(open: Res<OpenPanel>, mut highlights: ResMut<LotHighlights>) {
    let Some(lot) = open.lot() else {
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
    prompt: Res<DemolishPrompt>,
    board: Res<Board>,
    treasury: Res<Treasury>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut panel: Single<&mut ActionPanel, With<ConstructionPanel>>,
) {
    let content = open.lot().and_then(|lot| {
        let confirming = prompt.0 == Some(lot);
        lot_actions(&board, lot, treasury.gold, confirming, &balance, &loadout)
    });
    panel.set_if_neq(ActionPanel(content));
}

fn press_construction_action(
    pressed: On<ActionPressed>,
    mut open: ResMut<OpenPanel>,
    mut grab: ResMut<MoveGrab>,
    mut prompt: ResMut<DemolishPrompt>,
    mut raises: MessageWriter<RaiseConstruction>,
    mut demolitions: MessageWriter<Demolish>,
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
        PanelCommand::Demolish(lot) if prompt.0 == Some(lot) => {
            prompt.0 = None;
            demolitions.write(Demolish { lot });
        }
        PanelCommand::Demolish(lot) => prompt.0 = Some(lot),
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
    *open = OpenPanel::Lot(Lot::new(1, 1));
}

const DEMOLISH_DEMO_LOT: Lot = Lot::new(1, 1);
const DEMOLISH_DEMO_PAID: u32 = 175;

fn run_demolish_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut treasury: ResMut<Treasury>,
    mut open: ResMut<OpenPanel>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    board.place(
        DEMOLISH_DEMO_LOT,
        Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows),
    );
    board.pay(DEMOLISH_DEMO_LOT, DEMOLISH_DEMO_PAID);
    board.place_upgrade(Lot::new(1, 0), UpgradeKind::Forge);
    treasury.gold = DEMO_GOLD;
    *open = OpenPanel::Lot(DEMOLISH_DEMO_LOT);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::demolition::DemolishRefusal;
    use crate::board::raising::RaiseRefusal;
    use crate::meta::omens::Omen;

    const MOVE_ACTION: usize = 0;
    const RAISE_ACTION: usize = 1;
    const DEMOLISH_ACTION: usize = 2;

    const LOT: Lot = Lot::new(1, 1);

    fn actions(construction: Construction, gold: u32) -> Vec<PanelAction> {
        let mut board = Board::default();
        board.place(LOT, construction);
        lot_actions(
            &board,
            LOT,
            gold,
            false,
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
    fn in_a_small_realm_the_panel_shows_the_lower_price_of_the_level() {
        let mut board = Board::default();
        let tower = Construction::specialized(ConstructionKind::Tower, Specialization::RapidFire);
        board.place(LOT, tower);
        let loadout = RunLoadout {
            omen: Some(Omen::SmallRealm),
            ..RunLoadout::default()
        };
        let balance = Balance::default();
        let price = (100.0 * balance.omens.small_realm_level_price).round() as u32;
        let panel = lot_actions(&board, LOT, price, false, &balance, &loadout).unwrap();
        assert_eq!(
            panel.actions[RAISE_ACTION].label,
            format!("Subir nível ({price})")
        );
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
    fn demolishing_shows_the_refund_and_asks_again() {
        let mut board = Board::default();
        board.place(LOT, Construction::new(ConstructionKind::Tower));
        board.pay(LOT, 45);
        let shown = |board: &Board, confirming| {
            let content = lot_actions(
                board,
                LOT,
                0,
                confirming,
                &Balance::default(),
                &RunLoadout::default(),
            )
            .unwrap();
            content.actions[DEMOLISH_ACTION].clone()
        };
        let first = shown(&board, false);
        assert_eq!(first.label, "Demolir (+22)");
        assert!(first.enabled());
        assert_eq!(shown(&board, true).label, "Confirmar demolição (+22)");
        board.place(LOT, Construction::at_level(ConstructionKind::Tower, 3));
        assert!(!shown(&board, false).enabled());
    }

    #[test]
    fn an_upgrade_only_offers_the_demolition() {
        let mut board = Board::default();
        board.place_upgrade(LOT, UpgradeKind::Forge);
        let content = lot_actions(
            &board,
            LOT,
            500,
            false,
            &Balance::default(),
            &RunLoadout::default(),
        )
        .unwrap();
        assert_eq!(content.title, "Forja");
        let commands: Vec<PanelCommand> = content.actions.iter().map(|a| a.command).collect();
        assert_eq!(commands, [PanelCommand::Demolish(LOT)]);
    }

    #[test]
    fn a_rooted_construction_shows_why_it_neither_moves_nor_falls() {
        let mut board = Board::default();
        board.place(LOT, Construction::new(ConstructionKind::Tower));
        board.grant_seal(LOT, Some(crate::cards::seals::Seal::Rooted));
        let content = lot_actions(
            &board,
            LOT,
            500,
            false,
            &Balance::default(),
            &RunLoadout::default(),
        )
        .unwrap();
        assert_eq!(
            content.title,
            "Torre · Nível 1 · Fincada: +1 nível, preso ao Lote"
        );
        let obstacle = |index: usize| content.actions[index].obstacle.as_deref();
        assert_eq!(obstacle(0), Some(MoveRefusal::Rooted.text()));
        assert_eq!(obstacle(2), Some(DemolishRefusal::Rooted.text()));
    }

    #[test]
    fn closing_or_changing_the_panel_forgets_the_first_click() {
        let mut app = App::new();
        app.insert_resource(OpenPanel::Lot(LOT))
            .insert_resource(DemolishPrompt(Some(LOT)))
            .add_systems(Update, forget_demolish_prompt);
        app.update();
        assert_eq!(app.world().resource::<DemolishPrompt>().0, Some(LOT));
        for panel in [OpenPanel::Closed, OpenPanel::Lot(Lot::new(0, 0))] {
            app.insert_resource(DemolishPrompt(Some(LOT)))
                .insert_resource(panel);
            app.update();
            assert_eq!(app.world().resource::<DemolishPrompt>().0, None);
        }
    }

    #[test]
    fn an_empty_lot_has_no_panel() {
        let board = Board::default();
        assert_eq!(
            lot_actions(
                &board,
                LOT,
                500,
                false,
                &Balance::default(),
                &RunLoadout::default()
            ),
            None
        );
    }
}
