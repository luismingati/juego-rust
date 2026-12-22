use bevy::prelude::*;

use crate::board::Board;
use crate::buildings::works::{
    BuyWork, Work, WorkDay, WorkRefusal, Works, validate_work, work_completed, work_gain,
    work_price,
};
use crate::buildings::{Building, BuildingKind};
use crate::cards::CardId;
use crate::cards::reserve::Reserve;
use crate::cards::run_rules::run_rules;
use crate::core::balance::Balance;
use crate::core::grid::{footprint_rect, tile_center};
use crate::economy::Treasury;
use crate::meta::loadout::RunLoadout;
use crate::rounds::RoundState;
use crate::rounds::calendar::BossHistory;
use crate::ui::action_panel::{
    ActionPanel, ActionPanelSet, ActionPressed, OpenPanel, PanelAction, PanelCommand, PanelContent,
    action_panel, close_stale_panel,
};
use crate::ui::move_view::{Cursor, PlanningHands, grab_and_drop};
use crate::ui::play_choice_view::{ChoiceMatter, PlayChoice};
use crate::ui::pointer::{FallbackCursor, PointerOverUi, WorldInput};
use crate::world::map::{CASTLE_TILE, Footprint, TILE};

pub struct WorksPanelPlugin;

impl Plugin for WorksPanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_work)
            .add_systems(Startup, spawn_works_panel)
            .add_systems(
                Update,
                open_on_castle.after(grab_and_drop).before(WorldInput),
            )
            .add_systems(
                Update,
                fill_works_panel
                    .after(close_stale_panel)
                    .before(ActionPanelSet),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok() {
            match std::env::var("JUEGO_DEMO").as_deref() {
                Ok("works") => {
                    app.add_systems(Update, run_works_demo.before(grab_and_drop));
                }
                Ok("reign-works") => {
                    app.add_systems(Update, run_reign_works_demo.before(grab_and_drop));
                }
                _ => {}
            }
        }
    }
}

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
    day: WorkDay,
    gold: u32,
    balance: &Balance,
    loadout: &RunLoadout,
) -> PanelAction {
    let bought = works.count(work);
    let terms = balance.works.terms(work);
    let label = if work_completed(bought, terms) {
        work.name().to_string()
    } else {
        format!(
            "{} ({})",
            work.name(),
            work_price(work, works, &balance.works)
        )
    };
    let gain = work_gain(work, works, balance, loadout);
    let detail = match terms.limit {
        Some(1) => gain,
        _ => format!("{gain}\nCompradas: {bought}"),
    };
    PanelAction {
        command: PanelCommand::Buy(work),
        label,
        detail,
        obstacle: validate_work(work, works, day, gold, &balance.works)
            .err()
            .map(WorkRefusal::text),
    }
}

pub fn works_content(
    anchor: Vec2,
    works: &Works,
    day: WorkDay,
    gold: u32,
    balance: &Balance,
    loadout: &RunLoadout,
) -> PanelContent {
    let action = |work| work_action(work, works, day, gold, balance, loadout);
    let (actions, beside) = Work::beside_what_they_open()
        .map(|(work, opened)| (action(work), opened.map(action)))
        .unzip();
    PanelContent {
        title: "Obras do Castelo".to_string(),
        tree: Vec::new(),
        anchor,
        actions,
        beside,
    }
}

fn spawn_works_panel(mut commands: Commands) {
    commands.spawn((Name::new("WorksPanel"), WorksPanel, action_panel()));
}

fn open_on_castle(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    over_ui: Res<PointerOverUi>,
    hands: PlanningHands,
    cursor: Cursor,
    buildings: Query<(&Building, &Footprint)>,
    mut open: ResMut<OpenPanel>,
) {
    if !hands.free() || over_ui.0 || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let on_castle = cursor.world().is_some_and(|at| {
        buildings.iter().any(|(building, footprint)| {
            building.kind == BuildingKind::Castle && castle_click_area(footprint).contains(at)
        })
    });
    if on_castle {
        *open = OpenPanel::Works;
        mouse.clear_just_pressed(MouseButton::Left);
    }
}

fn fill_works_panel(
    open: Res<OpenPanel>,
    works: Res<Works>,
    treasury: Res<Treasury>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    bosses: Res<BossHistory>,
    round: Res<RoundState>,
    reserve: Res<Reserve>,
    board: Res<Board>,
    buildings: Query<(&Building, &Footprint)>,
    mut panel: Single<&mut ActionPanel, With<WorksPanel>>,
) {
    let rules = run_rules(&loadout, &balance);
    let content = buildings
        .iter()
        .find(|(building, _)| *open == OpenPanel::Works && building.kind == BuildingKind::Castle)
        .map(|(_, footprint)| {
            let anchor = footprint_rect(footprint).max;
            works_content(
                anchor,
                &works,
                WorkDay::of(&round, &bosses, &reserve, &board, &rules),
                treasury.gold,
                &balance,
                &loadout,
            )
        });
    panel.set_if_neq(ActionPanel(content));
}

fn press_work(
    pressed: On<ActionPressed>,
    mut purchases: MessageWriter<BuyWork>,
    mut choice: ResMut<PlayChoice>,
    mut open: ResMut<OpenPanel>,
) {
    match pressed.0 {
        PanelCommand::Buy(Work::SealHouse) => {
            choice.0 = Some(ChoiceMatter::Seal);
            *open = OpenPanel::Closed;
        }
        PanelCommand::Buy(work) => {
            purchases.write(BuyWork(work));
        }
        _ => {}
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

const REIGN_DEMO_GOLD: u32 = 4_000;
const REIGN_DEMO_DAY: u32 = 19;
const REIGN_DEMO_WORKS: [Work; 8] = [
    Work::Walls,
    Work::Keep,
    Work::Battlements,
    Work::Battlements,
    Work::Armory,
    Work::Armory,
    Work::SecondReserve,
    Work::WiderCourt,
];

fn run_reign_works_demo(
    mut frame: Local<u32>,
    mut round: ResMut<RoundState>,
    mut bosses: ResMut<BossHistory>,
    mut treasury: ResMut<Treasury>,
    mut reserve: ResMut<Reserve>,
    mut purchases: MessageWriter<BuyWork>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut fallback: ResMut<FallbackCursor>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    round.round = REIGN_DEMO_DAY;
    bosses.first_fall = Some(15);
    treasury.gold = REIGN_DEMO_GOLD;
    *reserve = Reserve::holding(&[Some(CardId::Tower)]);
    purchases.write_batch(REIGN_DEMO_WORKS.map(BuyWork));
    fallback.0 = Some(tile_center(CASTLE_TILE));
    mouse.press(MouseButton::Left);
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEEP: usize = 1;
    const RESERVE: usize = 2;
    const COURT: usize = 3;

    fn actions(gold: u32, balance: &Balance) -> Vec<PanelAction> {
        let loadout = RunLoadout::default();
        works_content(
            Vec2::ZERO,
            &Works::default(),
            WorkDay::default(),
            gold,
            balance,
            &loadout,
        )
        .actions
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
        assert_eq!(shown[KEEP].label, "Torreão (120)");
        assert_eq!(shown[KEEP].obstacle.as_deref(), Some("Ouro insuficiente"));
    }

    #[test]
    fn a_work_sold_once_shows_its_price_without_a_count() {
        let shown = actions(200, &Balance::default());
        assert_eq!(shown[RESERVE].label, "Segunda Reserva (150)");
        assert_eq!(shown[RESERVE].detail, "Guarda mais 1 carta entre os dias");
        assert!(shown[RESERVE].enabled());
        assert_eq!(shown[COURT].label, "Corte ampliada (250)");
        assert_eq!(shown[COURT].detail, "+1 carta por Mão, a partir da próxima");
        assert_eq!(shown[COURT].obstacle.as_deref(), Some("Ouro insuficiente"));
    }

    #[test]
    fn a_second_grade_work_says_what_opens_it_and_how_much_it_already_gives() {
        let balance = Balance::default();
        let early = works_content(
            Vec2::ZERO,
            &Works::default(),
            WorkDay::default(),
            9_999,
            &balance,
            &RunLoadout::default(),
        );
        let closed = early.beside[0].as_ref().expect("Ameias");
        assert_eq!(closed.label, "Ameias (400)");
        assert_eq!(closed.obstacle.as_deref(), Some("Abre no Reinado"));
        let works = Works::owning(&[(Work::Walls, 1), (Work::Battlements, 2)]);
        let shown = works_content(
            Vec2::ZERO,
            &works,
            WorkDay {
                round: 20,
                reigning: true,
                sealable: true,
                ..default()
            },
            9_999,
            &balance,
            &RunLoadout::default(),
        );
        let beside = |row: usize| shown.beside[row].as_ref();
        let open = beside(0).expect("Ameias");
        assert_eq!(open.label, "Ameias (785)");
        assert_eq!(open.detail, "Vida das tropas ×1,1\nCompradas: 2");
        assert!(open.enabled());
        assert!(shown.actions[0].enabled());
        assert_eq!(
            beside(KEEP).and_then(|armory| armory.obstacle.as_deref()),
            Some("Abre com Torreão")
        );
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
