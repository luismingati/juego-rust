use bevy::prelude::*;

use crate::buildings::works::{
    BuyWork, Work, Works, validate_work, work_completed, work_gain, work_price,
};
use crate::buildings::{Building, BuildingKind};
use crate::core::balance::Balance;
use crate::core::grid::{footprint_rect, tile_center};
use crate::economy::Treasury;
use crate::meta::loadout::RunLoadout;
use crate::ui::action_panel::{
    ActionPanel, ActionPanelSet, ActionPressed, PanelAction, PanelContent, action_panel,
};
use crate::ui::construction_panel::OpenConstruction;
use crate::ui::move_view::{Cursor, MoveGrab, PlanningHands, grab_and_drop};
use crate::ui::pointer::{FallbackCursor, PauseInput, PointerOverUi, WorldInput, take_cancel};
use crate::world::map::{CASTLE_TILE, Footprint, TILE};

pub struct WorksPanelPlugin;

impl Plugin for WorksPanelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OpenWorks>()
            .add_observer(press_work)
            .add_systems(Startup, spawn_works_panel)
            .add_systems(
                Update,
                (
                    close_with_cancel.before(PauseInput),
                    open_on_castle.after(grab_and_drop),
                )
                    .chain()
                    .before(WorldInput),
            )
            .add_systems(
                Update,
                (close_stale_works, fill_works_panel.before(ActionPanelSet))
                    .chain()
                    .after(WorldInput),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("works")
        {
            app.add_systems(Update, run_works_demo.before(grab_and_drop));
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenWorks(pub bool);

#[derive(Component)]
struct WorksPanel;

const CASTLE_ROOF: f32 = TILE;

pub fn castle_click_area(footprint: &Footprint) -> Rect {
    let mut area = footprint_rect(footprint);
    area.max.y += CASTLE_ROOF;
    area
}

fn work_action(
    work: Work,
    works: &Works,
    gold: u32,
    balance: &Balance,
    loadout: &RunLoadout,
) -> PanelAction {
    let bought = works.count(work);
    let terms = balance.works.terms(work);
    let label = if work_completed(bought, terms) {
        work.name().to_string()
    } else {
        format!("{} ({})", work.name(), work_price(bought, terms))
    };
    let gain = work_gain(work, bought, balance, loadout);
    let detail = match terms.limit {
        Some(1) => gain,
        _ => format!("{gain}\nCompradas: {bought}"),
    };
    PanelAction {
        label,
        detail,
        obstacle: validate_work(bought, gold, terms)
            .err()
            .map(|refusal| refusal.text().to_string()),
    }
}

pub fn works_content(
    anchor: Vec2,
    works: &Works,
    gold: u32,
    balance: &Balance,
    loadout: &RunLoadout,
) -> PanelContent {
    PanelContent {
        title: "Obras do Castelo".to_string(),
        anchor,
        actions: Work::ALL
            .map(|work| work_action(work, works, gold, balance, loadout))
            .to_vec(),
    }
}

fn spawn_works_panel(mut commands: Commands) {
    commands.spawn((Name::new("WorksPanel"), WorksPanel, action_panel()));
}

fn close_with_cancel(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut open: ResMut<OpenWorks>,
) {
    if open.0 && take_cancel(&mut mouse, &mut keys) {
        open.0 = false;
    }
}

fn open_on_castle(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    over_ui: Res<PointerOverUi>,
    hands: PlanningHands,
    cursor: Cursor,
    buildings: Query<(&Building, &Footprint)>,
    mut open: ResMut<OpenWorks>,
) {
    if !hands.free() || over_ui.0 || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let on_castle = cursor.world().is_some_and(|at| {
        buildings.iter().any(|(building, footprint)| {
            building.kind == BuildingKind::Castle && castle_click_area(footprint).contains(at)
        })
    });
    open.set_if_neq(OpenWorks(on_castle));
    if on_castle {
        mouse.clear_just_pressed(MouseButton::Left);
    }
}

fn close_stale_works(
    hands: PlanningHands,
    construction: Res<OpenConstruction>,
    grab: Res<MoveGrab>,
    mut open: ResMut<OpenWorks>,
) {
    if open.0 && (!hands.free() || construction.0.is_some() || grab.from.is_some()) {
        open.0 = false;
    }
}

fn fill_works_panel(
    open: Res<OpenWorks>,
    works: Res<Works>,
    treasury: Res<Treasury>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    buildings: Query<(&Building, &Footprint)>,
    mut panel: Single<&mut ActionPanel, With<WorksPanel>>,
) {
    let content = buildings
        .iter()
        .find(|(building, _)| open.0 && building.kind == BuildingKind::Castle)
        .map(|(_, footprint)| {
            let anchor = footprint_rect(footprint).max;
            works_content(anchor, &works, treasury.gold, &balance, &loadout)
        });
    panel.set_if_neq(ActionPanel(content));
}

fn press_work(
    pressed: On<ActionPressed>,
    panels: Query<(), With<WorksPanel>>,
    mut purchases: MessageWriter<BuyWork>,
) {
    if !panels.contains(pressed.panel) {
        return;
    }
    if let Some(work) = Work::ALL.get(pressed.index) {
        purchases.write(BuyWork(*work));
    }
}

const DEMO_FRAME: u32 = 30;
const DEMO_GOLD: u32 = 80 + 120 + 150 + 170;

fn run_works_demo(
    mut frame: Local<u32>,
    mut treasury: ResMut<Treasury>,
    mut purchases: MessageWriter<BuyWork>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut fallback: ResMut<FallbackCursor>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    treasury.gold = DEMO_GOLD;
    purchases.write(BuyWork(Work::Walls));
    purchases.write(BuyWork(Work::Keep));
    purchases.write(BuyWork(Work::SecondReserve));
    fallback.0 = Some(tile_center(CASTLE_TILE));
    mouse.press(MouseButton::Left);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actions(gold: u32, balance: &Balance) -> Vec<PanelAction> {
        let loadout = RunLoadout::default();
        works_content(Vec2::ZERO, &Works::default(), gold, balance, &loadout).actions
    }

    #[test]
    fn each_work_shows_effect_price_and_how_many_were_bought() {
        let shown = actions(100, &Balance::default());
        assert_eq!(shown[0].label, "Muralhas reforçadas (80)");
        assert_eq!(
            shown[0].detail,
            "+500 de vida máxima, já curada\nCompradas: 0"
        );
        assert!(shown[0].enabled());
        assert_eq!(shown[1].label, "Torreão (120)");
        assert_eq!(shown[1].obstacle.as_deref(), Some("Ouro insuficiente"));
    }

    #[test]
    fn a_work_sold_once_shows_its_price_without_a_count() {
        let shown = actions(200, &Balance::default());
        assert_eq!(shown[2].label, "Segunda Reserva (150)");
        assert_eq!(shown[2].detail, "Guarda mais 1 carta entre os dias");
        assert!(shown[2].enabled());
        assert_eq!(shown[3].label, "Corte ampliada (250)");
        assert_eq!(shown[3].detail, "+1 carta por Mão, a partir da próxima");
        assert_eq!(shown[3].obstacle.as_deref(), Some("Ouro insuficiente"));
    }

    #[test]
    fn a_completed_work_loses_its_price() {
        let mut balance = Balance::default();
        balance.works.walls.limit = Some(0);
        let shown = actions(1_000, &balance);
        assert_eq!(shown[0].label, "Muralhas reforçadas");
        assert_eq!(shown[0].obstacle.as_deref(), Some("Concluída"));
    }

    #[test]
    fn the_castle_is_clicked_on_its_walls_and_roof_only() {
        let footprint = Footprint {
            min: IVec2::new(2, 9),
            size: IVec2::new(5, 3),
        };
        let walls = footprint_rect(&footprint);
        let area = castle_click_area(&footprint);
        assert!(area.contains(walls.center()));
        assert!(area.contains(Vec2::new(walls.center().x, walls.max.y + 0.9 * TILE)));
        assert!(!area.contains(Vec2::new(walls.max.x + 1.0, walls.center().y)));
        assert!(!area.contains(Vec2::new(walls.center().x, walls.min.y - 1.0)));
    }
}
