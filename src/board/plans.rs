use std::collections::BTreeSet;

use crate::board::influence::{UpgradeBoost, UpgradeKind};
use crate::board::{Board, ConstructionKind, Lot, cross};
use crate::core::text::percent;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlanKind {
    Row,
    Square,
    Garrison,
    Courtyard,
}

impl PlanKind {
    pub const COUNT: usize = 4;
    pub const ALL: [Self; Self::COUNT] = [Self::Row, Self::Square, Self::Garrison, Self::Courtyard];

    pub fn formed_name(self) -> &'static str {
        match self {
            Self::Row => "Fileira formada",
            Self::Square => "Praça formada",
            Self::Garrison => "Guarnição formada",
            Self::Courtyard => "Pátio formado",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Row => "Fileira",
            Self::Square => "Praça",
            Self::Garrison => "Guarnição",
            Self::Courtyard => "Pátio",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanLevels([u32; PlanKind::COUNT]);

impl PlanLevels {
    pub fn of(self, kind: PlanKind) -> u32 {
        self.0[kind as usize]
    }

    pub fn raise(&mut self, kind: PlanKind) {
        self.0[kind as usize] += 1;
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlanBalance {
    pub row_damage: f32,
    pub row_damage_per_level: f32,
    pub square_health: f32,
    pub square_health_per_level: f32,
    pub garrison_levels: u32,
    pub garrison_levels_per_level: u32,
    pub courtyard_counts: u32,
    pub courtyard_counts_per_level: u32,
}

impl Default for PlanBalance {
    fn default() -> Self {
        Self {
            row_damage: 0.4,
            row_damage_per_level: 0.2,
            square_health: 0.4,
            square_health_per_level: 0.2,
            garrison_levels: 2,
            garrison_levels_per_level: 1,
            courtyard_counts: 2,
            courtyard_counts_per_level: 1,
        }
    }
}

fn grown(base: f32, per_level: f32, board: &Board, kind: PlanKind) -> f32 {
    base + per_level * board.plan_level(kind) as f32
}

pub fn row_bonus(board: &Board, balance: &PlanBalance) -> f32 {
    let (base, step) = (balance.row_damage, balance.row_damage_per_level);
    grown(base, step, board, PlanKind::Row)
}

pub fn square_bonus(board: &Board, balance: &PlanBalance) -> f32 {
    let (base, step) = (balance.square_health, balance.square_health_per_level);
    grown(base, step, board, PlanKind::Square)
}

pub fn garrison_levels(board: &Board, balance: &PlanBalance) -> u32 {
    let level = board.plan_level(PlanKind::Garrison);
    balance.garrison_levels + balance.garrison_levels_per_level * level
}

pub fn courtyard_counts(board: &Board, balance: &PlanBalance) -> u32 {
    let level = board.plan_level(PlanKind::Courtyard);
    balance.courtyard_counts + balance.courtyard_counts_per_level * level
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormedPlan {
    pub kind: PlanKind,
    pub lots: Vec<Lot>,
    pub gains: Vec<Lot>,
}

impl FormedPlan {
    fn rewarding_all(kind: PlanKind, lots: Vec<Lot>) -> Self {
        Self {
            kind,
            gains: lots.clone(),
            lots,
        }
    }

    fn rewarding_the_middle(kind: PlanKind, middle: Lot, around: [Lot; 4]) -> Self {
        Self {
            kind,
            lots: std::iter::once(middle).chain(around).collect(),
            gains: vec![middle],
        }
    }
}

const ROW_LENGTH: usize = 3;

fn built(board: &Board, lot: Lot) -> Option<ConstructionKind> {
    board
        .construction(lot)
        .map(|construction| construction.kind)
}

fn row_from(board: &Board, start: Lot) -> Option<FormedPlan> {
    let kind = built(board, start)?;
    let same = |x: u32| built(board, Lot::new(x, start.y)) == Some(kind);
    if start.x > 0 && same(start.x - 1) {
        return None;
    }
    let lots: Vec<Lot> = (start.x..board.size().x)
        .take_while(|x| same(*x))
        .map(|x| Lot::new(x, start.y))
        .collect();
    (lots.len() >= ROW_LENGTH).then(|| FormedPlan::rewarding_all(PlanKind::Row, lots))
}

fn all_different(kinds: &[ConstructionKind]) -> bool {
    kinds
        .iter()
        .enumerate()
        .all(|(index, kind)| !kinds[..index].contains(kind))
}

fn kinds_at(board: &Board, lots: &[Lot]) -> Option<Vec<ConstructionKind>> {
    lots.iter().map(|lot| built(board, *lot)).collect()
}

fn square_from(board: &Board, corner: Lot) -> Option<FormedPlan> {
    let Lot { x, y } = corner;
    let lots = vec![
        corner,
        Lot::new(x + 1, y),
        Lot::new(x, y + 1),
        Lot::new(x + 1, y + 1),
    ];
    all_different(&kinds_at(board, &lots)?)
        .then(|| FormedPlan::rewarding_all(PlanKind::Square, lots))
}

fn surrounded(board: &Board, middle: Lot) -> Option<([Lot; 4], Vec<ConstructionKind>)> {
    let around: [Lot; 4] = cross(board, middle).collect::<Vec<_>>().try_into().ok()?;
    let kinds = kinds_at(board, &around)?;
    Some((around, kinds))
}

pub fn garrison_at(board: &Board, middle: Lot) -> Option<FormedPlan> {
    let center = built(board, middle)?;
    let (around, kinds) = surrounded(board, middle)?;
    let guards = kinds[0];
    (guards != center && kinds.iter().all(|kind| *kind == guards))
        .then(|| FormedPlan::rewarding_the_middle(PlanKind::Garrison, middle, around))
}

pub fn courtyard_at(board: &Board, middle: Lot) -> Option<FormedPlan> {
    if board.upgrade(middle)? == UpgradeKind::Mirror {
        return None;
    }
    let (around, kinds) = surrounded(board, middle)?;
    all_different(&kinds)
        .then(|| FormedPlan::rewarding_the_middle(PlanKind::Courtyard, middle, around))
}

fn plan_from(board: &Board, kind: PlanKind, anchor: Lot) -> Option<FormedPlan> {
    match kind {
        PlanKind::Row => row_from(board, anchor),
        PlanKind::Square => square_from(board, anchor),
        PlanKind::Garrison => garrison_at(board, anchor),
        PlanKind::Courtyard => courtyard_at(board, anchor),
    }
}

pub fn plans_of(board: &Board, kind: PlanKind) -> impl Iterator<Item = FormedPlan> + '_ {
    board
        .lots()
        .filter_map(move |anchor| plan_from(board, kind, anchor))
}

fn gains(board: &Board, kind: PlanKind, lot: Lot) -> bool {
    plans_of(board, kind).any(|plan| plan.gains.contains(&lot))
}

fn row_boost(kind: ConstructionKind, bonus: f32) -> UpgradeBoost {
    let none = UpgradeBoost::default();
    match kind {
        ConstructionKind::Monastery => UpgradeBoost {
            heal: bonus,
            ..none
        },
        _ => UpgradeBoost {
            damage: bonus,
            ..none
        },
    }
}

fn square_boost(kind: ConstructionKind, bonus: f32) -> UpgradeBoost {
    let none = UpgradeBoost::default();
    match kind {
        ConstructionKind::Tower => UpgradeBoost {
            damage: bonus,
            ..none
        },
        _ => UpgradeBoost {
            health: bonus,
            ..none
        },
    }
}

pub fn plan_boost(board: &Board, lot: Lot, balance: &PlanBalance) -> UpgradeBoost {
    let none = UpgradeBoost::default();
    let Some(kind) = built(board, lot) else {
        return none;
    };
    if matches!(kind, ConstructionKind::Market | ConstructionKind::House) {
        return none;
    }
    let row = match gains(board, PlanKind::Row, lot) {
        true => row_boost(kind, row_bonus(board, balance)),
        false => none,
    };
    let square = match gains(board, PlanKind::Square, lot) {
        true => square_boost(kind, square_bonus(board, balance)),
        false => none,
    };
    row.plus(square)
}

pub fn formed_plans(board: &Board) -> Vec<FormedPlan> {
    PlanKind::ALL
        .into_iter()
        .flat_map(|kind| plans_of(board, kind))
        .collect()
}

pub fn plans_at(board: &Board, lot: Lot) -> Vec<FormedPlan> {
    formed_plans(board)
        .into_iter()
        .filter(|plan| plan.lots.contains(&lot))
        .collect()
}

pub fn formed_kinds(board: &Board) -> BTreeSet<PlanKind> {
    formed_plans(board)
        .into_iter()
        .map(|plan| plan.kind)
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResizedPlan {
    pub before: FormedPlan,
    pub after: FormedPlan,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanChanges {
    pub formed: Vec<FormedPlan>,
    pub broken: Vec<FormedPlan>,
    pub resized: Vec<ResizedPlan>,
}

impl PlanChanges {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

fn same_row(before: (&Board, &FormedPlan), after: (&Board, &FormedPlan)) -> bool {
    let (old, new) = (before.1, after.1);
    old.kind == PlanKind::Row
        && new.kind == PlanKind::Row
        && old.lots.iter().any(|lot| new.lots.contains(lot))
        && built(before.0, old.lots[0]) == built(after.0, new.lots[0])
}

pub fn widest_plan(board: &Board) -> Option<PlanKind> {
    let mut widest: Option<FormedPlan> = None;
    for plan in formed_plans(board) {
        if widest
            .as_ref()
            .is_none_or(|top| plan.lots.len() > top.lots.len())
        {
            widest = Some(plan);
        }
    }
    widest.map(|plan| plan.kind)
}

pub fn plan_step_text(kind: PlanKind, levels: u32, board: &Board, balance: &PlanBalance) -> String {
    let mut next = board.clone();
    for _ in 0..levels {
        next.raise_plan(kind);
    }
    let shares = |bonus: fn(&Board, &PlanBalance) -> f32| {
        let (now, then) = (bonus(board, balance), bonus(&next, balance));
        format!("+{}% para +{}%", percent(now), percent(then))
    };
    let counts = |count: fn(&Board, &PlanBalance) -> u32, unit: &str| {
        let (now, then) = (count(board, balance), count(&next, balance));
        format!("{now} para {then} {unit}")
    };
    match kind {
        PlanKind::Row => shares(row_bonus),
        PlanKind::Square => shares(square_bonus),
        PlanKind::Garrison => counts(garrison_levels, "níveis"),
        PlanKind::Courtyard => counts(courtyard_counts, "vezes"),
    }
}

pub fn foresee(board: &Board, change: impl FnOnce(&mut Board)) -> PlanChanges {
    let mut next = board.clone();
    change(&mut next);
    plan_changes(board, &next)
}

pub fn plan_bonus_text(kind: PlanKind, board: &Board, balance: &PlanBalance) -> String {
    match kind {
        PlanKind::Row => {
            let bonus = percent(row_bonus(board, balance));
            format!("+{bonus}% de dano (Monastério: +{bonus}% de cura)")
        }
        PlanKind::Square => {
            let bonus = percent(square_bonus(board, balance));
            format!("+{bonus}% de vida (Torre: +{bonus}% de dano)")
        }
        PlanKind::Garrison => {
            let levels = garrison_levels(board, balance);
            format!("A do meio luta {levels} níveis acima")
        }
        PlanKind::Courtyard => {
            let counts = courtyard_counts(board, balance);
            format!("A Melhoria do meio conta {counts} vezes")
        }
    }
}

pub fn plan_changes(before: &Board, after: &Board) -> PlanChanges {
    let mut old = formed_plans(before);
    let mut new = formed_plans(after);
    let mut resized = Vec::new();
    old.retain(|plan| {
        let kept = new
            .iter()
            .position(|other| other == plan || same_row((before, plan), (after, other)));
        let Some(index) = kept else {
            return true;
        };
        let other = new.remove(index);
        if other != *plan {
            resized.push(ResizedPlan {
                before: plan.clone(),
                after: other,
            });
        }
        false
    });
    PlanChanges {
        formed: new,
        broken: old,
        resized,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::board::Construction;
    use crate::board::levels::Specialization;
    use crate::cards::fusions::Fusion;
    use bevy::math::UVec2;

    pub(crate) fn sketch(rows: &[&str]) -> Board {
        let size = UVec2::new(rows[0].len() as u32, rows.len() as u32);
        let mut board = Board::new(size);
        for (from_top, row) in rows.iter().enumerate() {
            for (x, piece) in row.chars().enumerate() {
                let lot = Lot::new(x as u32, size.y - 1 - from_top as u32);
                put(&mut board, lot, piece);
            }
        }
        board
    }

    fn put(board: &mut Board, lot: Lot, piece: char) {
        let kind = match piece {
            'q' => ConstructionKind::Barracks,
            'l' => ConstructionKind::Lancery,
            'a' => ConstructionKind::Archery,
            'm' => ConstructionKind::Monastery,
            't' => ConstructionKind::Tower,
            '$' => ConstructionKind::Market,
            'c' => ConstructionKind::House,
            'F' => {
                board.place_upgrade(lot, UpgradeKind::Forge);
                return;
            }
            'E' => {
                board.place_upgrade(lot, UpgradeKind::Mirror);
                return;
            }
            _ => return,
        };
        board.place(lot, Construction::new(kind));
    }

    fn kinds(board: &Board) -> Vec<PlanKind> {
        formed_plans(board).iter().map(|plan| plan.kind).collect()
    }

    fn lots(cells: &[(u32, u32)]) -> Vec<Lot> {
        cells.iter().map(|(x, y)| Lot::new(*x, *y)).collect()
    }

    #[test]
    fn three_equal_buildings_side_by_side_form_a_row() {
        let board = sketch(&["...", "...", "qqq"]);
        let row = lots(&[(0, 0), (1, 0), (2, 0)]);
        assert_eq!(
            formed_plans(&board),
            vec![FormedPlan::rewarding_all(PlanKind::Row, row)]
        );
    }

    #[test]
    fn a_row_takes_its_whole_length_and_two_can_share_a_line_only_when_apart() {
        let five = formed_plans(&sketch(&["aaaaa"]));
        assert_eq!(five.len(), 1);
        assert_eq!(five[0].lots.len(), 5);
        let four = formed_plans(&sketch(&["taaaa"]));
        assert_eq!(four[0].lots, lots(&[(1, 0), (2, 0), (3, 0), (4, 0)]));
        assert_eq!(kinds(&sketch(&["qqq", "aaa"])), vec![PlanKind::Row; 2]);
    }

    #[test]
    fn columns_gaps_and_upgrades_do_not_make_a_row() {
        assert!(kinds(&sketch(&["q..", "q..", "q.."])).is_empty());
        assert!(kinds(&sketch(&["qq.qq"])).is_empty());
        assert!(kinds(&sketch(&["qFqq"])).is_empty());
        assert!(kinds(&sketch(&["qqa"])).is_empty());
    }

    #[test]
    fn four_different_buildings_in_a_square_form_a_plaza() {
        let board = sketch(&["...", ".tm", ".ql"]);
        assert_eq!(
            formed_plans(&board),
            vec![FormedPlan::rewarding_all(
                PlanKind::Square,
                lots(&[(1, 0), (2, 0), (1, 1), (2, 1)])
            )]
        );
        assert!(kinds(&sketch(&["tm", "qq"])).is_empty());
        assert!(kinds(&sketch(&["tF", "ql"])).is_empty());
        assert!(kinds(&sketch(&["t.", "ql"])).is_empty());
    }

    #[test]
    fn markets_and_houses_count_in_the_drawings() {
        assert_eq!(kinds(&sketch(&["$$$"])), vec![PlanKind::Row]);
        assert_eq!(kinds(&sketch(&["$c", "ql"])), vec![PlanKind::Square]);
    }

    #[test]
    fn four_equal_neighbours_guard_a_different_building() {
        let board = sketch(&[".q.", "qaq", ".q."]);
        let plans = formed_plans(&board);
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].kind, PlanKind::Garrison);
        assert_eq!(plans[0].gains, lots(&[(1, 1)]));
        assert_eq!(plans[0].lots.len(), 5);
        assert!(kinds(&sketch(&[".q.", "q.q", ".q."])).is_empty());
        assert!(kinds(&sketch(&[".q.", "qaq", ".l."])).is_empty());
        assert!(kinds(&sketch(&[".q.", "qaq", "..."])).is_empty());
        assert_eq!(
            kinds(&sketch(&[".q.", "qqq", ".q."])),
            vec![PlanKind::Row],
            "o meio igual aos quatro não é Guarnição"
        );
    }

    #[test]
    fn four_different_neighbours_make_a_courtyard_of_an_upgrade() {
        let board = sketch(&[".q.", "lFa", ".t."]);
        let plans = formed_plans(&board);
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].kind, PlanKind::Courtyard);
        assert_eq!(plans[0].gains, lots(&[(1, 1)]));
        assert!(kinds(&sketch(&[".q.", "lEa", ".t."])).is_empty());
        assert!(kinds(&sketch(&[".q.", "lFa", ".q."])).is_empty());
        assert!(kinds(&sketch(&[".q.", "lFa", ".F."])).is_empty());
    }

    #[test]
    fn the_edge_never_holds_the_middle_of_a_garrison_or_a_courtyard() {
        assert!(kinds(&sketch(&["q..", "aq.", "q.."])).is_empty());
        assert!(kinds(&sketch(&["q..", "Fl.", "a.."])).is_empty());
    }

    #[test]
    fn the_far_corner_of_the_largest_board_forms_every_plan() {
        let board = sketch(&["...lt", "...mq", "..q..", ".qaq.", "..q.."]);
        assert_eq!(kinds(&board), vec![PlanKind::Square, PlanKind::Garrison]);
        let board = sketch(&["..aaa", "...q.", "..lFt", "...m.", "....."]);
        assert_eq!(kinds(&board), vec![PlanKind::Row, PlanKind::Courtyard]);
    }

    #[test]
    fn a_building_sits_in_different_plans_and_in_two_squares_at_once() {
        let board = sketch(&["...", "lt.", "qqq"]);
        assert_eq!(kinds(&board), vec![PlanKind::Row]);
        let board = sketch(&["qla", "tmc", "qqq"]);
        let shared = plans_at(&board, Lot::new(1, 1));
        assert_eq!(
            shared.iter().map(|plan| plan.kind).collect::<Vec<_>>(),
            vec![PlanKind::Square, PlanKind::Square]
        );
        assert_eq!(formed_kinds(&board).len(), 2);
        assert!(plans_at(&board, Lot::new(9, 9)).is_empty());
    }

    #[test]
    fn levels_specializations_and_legendaries_keep_the_drawing() {
        let mut board = sketch(&["...", "...", "aaa"]);
        let raised = Construction {
            level: 7,
            ..Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows)
        };
        board.place(Lot::new(1, 0), raised);
        board.transform(Lot::new(2, 0), Fusion::EternalRain);
        assert_eq!(kinds(&board), vec![PlanKind::Row]);
    }

    #[test]
    fn playing_a_building_forms_grows_and_breaks_plans() {
        let two = sketch(&["....", "qq.."]);
        let three = sketch(&["....", "qqq."]);
        let four = sketch(&["....", "qqqq"]);
        let formed = plan_changes(&two, &three);
        assert_eq!(formed.formed, formed_plans(&three));
        assert!(formed.broken.is_empty() && formed.resized.is_empty());
        let grown = plan_changes(&three, &four);
        assert!(grown.formed.is_empty() && grown.broken.is_empty());
        assert_eq!(
            grown.resized,
            vec![ResizedPlan {
                before: formed_plans(&three).remove(0),
                after: formed_plans(&four).remove(0),
            }]
        );
        let broken = plan_changes(&three, &two);
        assert_eq!(broken.broken, formed_plans(&three));
        assert!(plan_changes(&three, &three).is_empty());
    }

    #[test]
    fn a_play_can_form_one_plan_and_break_another() {
        let before = sketch(&["lt.", "aqq"]);
        let after = sketch(&["lt.", "qqq"]);
        let changes = plan_changes(&before, &after);
        assert_eq!(changes.formed[0].kind, PlanKind::Row);
        assert_eq!(changes.broken[0].kind, PlanKind::Square);
    }

    #[test]
    fn rows_of_different_buildings_that_overlap_are_not_the_same_row() {
        let changes = plan_changes(&sketch(&["qqqaa"]), &sketch(&["qqaaa"]));
        assert_eq!(changes.formed.len(), 1);
        assert_eq!(changes.broken.len(), 1);
        assert!(changes.resized.is_empty());
    }

    #[test]
    fn swapping_and_emptying_lots_break_what_depended_on_them() {
        let before = sketch(&["..a", "qqq"]);
        let mut swapped = before.clone();
        swapped.swap(Lot::new(2, 1), Lot::new(1, 0));
        let changes = plan_changes(&before, &swapped);
        assert_eq!(changes.broken, formed_plans(&before));
        assert!(changes.formed.is_empty());
        let shrunk = plan_changes(&sketch(&["qqqq"]), &sketch(&[".qqq"]));
        assert_eq!(shrunk.resized.len(), 1);
        let middle = plan_changes(&sketch(&["qqqqq"]), &sketch(&["qq.qq"]));
        assert_eq!(middle.broken.len(), 1);
    }

    #[test]
    fn expanding_never_changes_the_plans() {
        let mut board = sketch(&["ql.", "aFt", "mqm"]);
        while board.can_expand() {
            let before = board.clone();
            board.expand();
            assert!(plan_changes(&before, &board).is_empty());
        }
    }

    #[test]
    fn the_levels_start_at_zero_and_survive_the_expansion() {
        let mut board = Board::starting();
        assert!(
            PlanKind::ALL
                .iter()
                .all(|kind| board.plan_level(*kind) == 0)
        );
        board.raise_plan(PlanKind::Square);
        board.raise_plan(PlanKind::Square);
        board.expand();
        assert_eq!(board.plan_level(PlanKind::Square), 2);
        assert_eq!(board.plan_level(PlanKind::Row), 0);
    }

    fn balance() -> PlanBalance {
        PlanBalance::default()
    }

    fn boost_at(board: &Board, x: u32, y: u32) -> UpgradeBoost {
        plan_boost(board, Lot::new(x, y), &balance())
    }

    #[test]
    fn a_row_gives_damage_and_the_monastery_heals_instead() {
        assert_eq!(boost_at(&sketch(&["qqq"]), 1, 0).damage, 0.4);
        let chapel = boost_at(&sketch(&["mmm"]), 1, 0);
        assert_eq!((chapel.damage, chapel.heal), (0.0, 0.4));
        assert_eq!(boost_at(&sketch(&["ttt"]), 0, 0).damage, 0.4);
        assert!(boost_at(&sketch(&["$$$"]), 0, 0).is_empty());
        assert!(boost_at(&sketch(&["ccc"]), 0, 0).is_empty());
        assert!(boost_at(&sketch(&["qqqa"]), 3, 0).is_empty());
    }

    #[test]
    fn a_square_gives_health_and_the_tower_shoots_harder_instead() {
        let board = sketch(&["tm", "q$"]);
        assert_eq!(boost_at(&board, 0, 0).health, 0.4);
        assert_eq!(boost_at(&board, 1, 1).health, 0.4);
        let tower = boost_at(&board, 0, 1);
        assert_eq!((tower.damage, tower.health), (0.4, 0.0));
        assert!(boost_at(&board, 1, 0).is_empty());
    }

    #[test]
    fn different_plans_add_up_and_two_squares_count_once() {
        let board = sketch(&["qla", "tmc", "..."]);
        assert_eq!(boost_at(&board, 1, 1).health, 0.4);
        let board = sketch(&["...", "lt.", "aqq"]);
        assert_eq!(boost_at(&board, 1, 0).health, 0.4);
        let corner = sketch(&["lt..", "aqqq"]);
        let shared = boost_at(&corner, 1, 0);
        assert_eq!((shared.damage, shared.health), (0.4, 0.4));
    }

    #[test]
    fn each_level_of_a_plan_adds_its_step() {
        let mut board = sketch(&["lt..", "aqqq"]);
        for kind in PlanKind::ALL {
            board.raise_plan(kind);
        }
        let shared = boost_at(&board, 1, 0);
        assert!((shared.damage - 0.6).abs() < 1e-6 && (shared.health - 0.6).abs() < 1e-6);
        assert_eq!(garrison_levels(&board, &balance()), 3);
        assert_eq!(courtyard_counts(&board, &balance()), 3);
    }

    #[test]
    fn the_widest_plan_wins_and_a_tie_follows_the_order_of_the_plans() {
        assert_eq!(widest_plan(&sketch(&["qq."])), None);
        let row = sketch(&["lat", "qqq"]);
        assert_eq!(widest_plan(&row), Some(PlanKind::Row));
        let square = sketch(&["la.", "mt.", "qqq"]);
        assert_eq!(widest_plan(&square), Some(PlanKind::Square));
        let tie = sketch(&["la..", "mt..", "qqqq"]);
        assert_eq!(widest_plan(&tie), Some(PlanKind::Row));
        let courtyard = sketch(&["qla", "mFt", ".$."]);
        assert_eq!(widest_plan(&courtyard), Some(PlanKind::Courtyard));
    }

    #[test]
    fn the_step_of_a_plan_shows_the_bonus_before_and_after() {
        let balance = PlanBalance::default();
        let board = sketch(&["..."]);
        let steps = PlanKind::ALL.map(|kind| plan_step_text(kind, 1, &board, &balance));
        assert_eq!(
            steps,
            [
                "+40% para +60%",
                "+40% para +60%",
                "2 para 3 níveis",
                "2 para 3 vezes",
            ]
        );
        assert_eq!(
            plan_step_text(PlanKind::Row, 2, &board, &balance),
            "+40% para +80%"
        );
    }

    mod battle {
        use super::*;
        use crate::board::influence::{boosted, boosted_tower, kill_count};
        use crate::board::levels::{MoveConstruction, TroopRank, fighting_level, troop_rank};
        use crate::board::multipliers::fielded_boost;
        use crate::board::refinements::housing_troops;
        use crate::board::specializations::TowerRank;
        use crate::board::squads::SquadMember;
        use crate::board::{BoardBuilding, market_income, squad_for};
        use crate::cards::decrees::Decrees;
        use crate::cards::hand::{Hand, PlayCard};
        use crate::cards::{CardId, lay_card};
        use crate::core::balance::Balance;
        use crate::core::sim::Sim;
        use crate::economy::Treasury;
        use crate::rounds::{RunPhase, StartBattle};
        use crate::units::UnitKind;
        use crate::units::combat::Health;
        use bevy::prelude::*;

        const MIDDLE: Lot = Lot::new(1, 1);

        fn planning(board: Board) -> Sim {
            let mut sim = Sim::new_run();
            sim.step();
            sim.world_mut().insert_resource(board);
            sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
            sim.step();
            sim
        }

        fn enter(sim: &mut Sim, phase: RunPhase) {
            sim.world_mut()
                .resource_mut::<NextState<RunPhase>>()
                .set(phase);
            sim.step();
        }

        #[test]
        fn playing_a_card_and_moving_do_what_the_preview_said() {
            let mut sim = planning(sketch(&["...", "tm.", "qq."]));
            let corner = Lot::new(2, 0);
            let before = sim.resource::<Board>();
            let foreseen = foresee(&before, |next| lay_card(next, CardId::Barracks, corner));
            assert_eq!(foreseen.formed.len(), 1);
            sim.world_mut()
                .insert_resource(Hand::dealt(vec![CardId::Barracks]));
            sim.world_mut().write_message(PlayCard {
                slot_in_hand: 0,
                lot: Some(corner),
            });
            sim.step();
            sim.step();
            let played = sim.resource::<Board>();
            assert_eq!(plan_changes(&before, &played), foreseen);

            let (from, to) = (Lot::new(0, 0), Lot::new(0, 1));
            let foreseen = foresee(&played, |next| {
                next.swap(from, to);
            });
            assert_eq!(foreseen.broken.len(), 1);
            sim.world_mut().write_message(MoveConstruction { from, to });
            sim.step();
            sim.step();
            assert_eq!(plan_changes(&played, &sim.resource::<Board>()), foreseen);
        }

        fn fielded(sim: &mut Sim, lot: Lot) -> Vec<(UpgradeBoost, TroopRank, Health)> {
            sim.world_mut()
                .query::<(&SquadMember, &UpgradeBoost, &TroopRank, &Health)>()
                .iter(sim.world())
                .filter(|(member, ..)| member.lot == lot)
                .map(|(_, boost, rank, health)| (*boost, *rank, *health))
                .collect()
        }

        fn battle(sim: &mut Sim) {
            sim.world_mut().write_message(StartBattle);
            sim.step();
            sim.step();
        }

        fn troop_damage(sim: &mut Sim, kind: UnitKind, lot: Lot) -> f32 {
            let stats = *sim.resource::<Balance>().combat(kind);
            let (boost, rank, _) = fielded(sim, lot)[0];
            boosted(stats, Some(&boost)).damage * rank.damage
        }

        #[test]
        fn three_barracks_in_a_row_hit_harder_until_the_middle_one_leaves() {
            let mut sim = planning(sketch(&["...", "...", "qqq"]));
            let base = sim.resource::<Balance>().warrior_combat.damage;
            battle(&mut sim);
            let end = Lot::new(0, 0);
            let strong = troop_damage(&mut sim, UnitKind::Warrior, end);
            assert!((strong - 1.4 * base).abs() < 1e-3);
            enter(&mut sim, RunPhase::Planning);
            sim.world_mut().write_message(MoveConstruction {
                from: Lot::new(1, 0),
                to: MIDDLE,
            });
            sim.step();
            sim.step();
            battle(&mut sim);
            let plain = troop_damage(&mut sim, UnitKind::Warrior, end);
            assert!((plain - base).abs() < 1e-3);
        }

        fn tower_damage(sim: &mut Sim) -> f32 {
            let stats = sim.resource::<Balance>().tower_attack;
            let (rank, boost) = sim
                .world_mut()
                .query::<(&BoardBuilding, &TowerRank, Option<&UpgradeBoost>)>()
                .iter(sim.world())
                .map(|(_, rank, boost)| (rank.0, boost.copied()))
                .next()
                .expect("tower");
            boosted_tower(stats, boost.as_ref()).damage * rank
        }

        #[test]
        fn a_square_hardens_the_troops_and_the_tower_already_standing() {
            let mut sim = planning(sketch(&["...", "tm.", "q.."]));
            let plain = tower_damage(&mut sim);
            sim.world_mut()
                .resource_mut::<Board>()
                .place(Lot::new(1, 0), Construction::new(ConstructionKind::Lancery));
            sim.step();
            assert!((tower_damage(&mut sim) - 1.4 * plain).abs() < 1e-3);
            battle(&mut sim);
            let (_, _, health) = fielded(&mut sim, Lot::new(0, 0))[0];
            let balance = sim.resource::<Balance>();
            let bonus = 1.4 + balance.lineages.iron_melee_health;
            let base = balance.warrior_combat.max_health;
            assert!((health.max - bonus * base).abs() < 1e-2);
        }

        #[test]
        fn a_row_of_monasteries_heals_more_and_the_level_raises_the_bonus() {
            let mut board = sketch(&["...", "...", "mmm"]);
            board.raise_plan(PlanKind::Row);
            let mut sim = planning(board);
            battle(&mut sim);
            let (boost, ..) = fielded(&mut sim, Lot::new(1, 0))[0];
            assert!((boost.heal - 0.6).abs() < 1e-6);
            assert_eq!(boost.damage, 0.0);
        }

        #[test]
        fn a_guarded_archery_fights_two_levels_up_without_changing_what_it_paid() {
            let mut sim = planning(sketch(&[".q.", "qaq", ".q."]));
            let balance = sim.resource::<Balance>();
            battle(&mut sim);
            let squad = fielded(&mut sim, MIDDLE);
            assert_eq!(squad.len(), balance.board.squad_sizes[2] as usize);
            assert_eq!(squad[0].1, troop_rank(3, &balance.constructions));
            let around = fielded(&mut sim, Lot::new(1, 0));
            assert_eq!(around.len(), balance.board.squad_sizes[0] as usize);
            let board = sim.resource::<Board>();
            assert_eq!(board.construction(MIDDLE).map(|c| c.level), Some(1));
            assert!(crate::board::refinements::pending_refinement(&board).is_none());
        }

        fn guarded(kind: ConstructionKind, level: u8) -> Board {
            let mut board = sketch(&[".q.", "q.q", ".q."]);
            board.place(MIDDLE, Construction::at_level(kind, level));
            board
        }

        #[test]
        fn a_guarded_building_past_level_three_asks_for_no_doctrine() {
            let archery =
                Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows);
            let mut board = guarded(ConstructionKind::Archery, 3);
            board.place(MIDDLE, archery);
            assert_eq!(fighting_level(&board, MIDDLE, &balance()), Some(5));
            assert!(crate::board::doctrines::pending_doctrine(&board).is_none());
            board.raise_plan(PlanKind::Garrison);
            assert_eq!(fighting_level(&board, MIDDLE, &balance()), Some(6));
            board.swap(Lot::new(1, 0), Lot::new(0, 0));
            assert_eq!(fighting_level(&board, MIDDLE, &balance()), Some(3));
        }

        #[test]
        fn a_guarded_market_earns_more_and_a_guarded_house_stops_at_three() {
            let balance = Balance::default().board;
            let market = guarded(ConstructionKind::Market, 1);
            assert_eq!(market_income(&market, &balance), 3 * balance.market_income);
            let troops = |level| {
                housing_troops(
                    &guarded(ConstructionKind::House, level),
                    Lot::new(1, 0),
                    &balance,
                )
            };
            assert_eq!([troops(1), troops(2), troops(3)], [3, 3, 3]);
        }

        fn courtyard(kind: UpgradeKind) -> Board {
            let mut board = sketch(&[".....", ".....", ".q...", "l.a.t", ".t..."]);
            board.place_upgrade(MIDDLE, kind);
            board
        }

        fn received(board: &Board, x: u32, y: u32) -> UpgradeBoost {
            let decrees = Decrees::default();
            fielded_boost(
                board,
                Lot::new(x, y),
                (&decrees).into(),
                &Balance::default(),
            )
        }

        #[test]
        fn the_courtyard_doubles_the_upgrade_over_its_whole_area() {
            let forge = courtyard(UpgradeKind::Forge);
            assert!((received(&forge, 1, 2).damage - 0.5).abs() < 1e-6);
            let banner = courtyard(UpgradeKind::Banner);
            assert!((received(&banner, 4, 1).speed - 0.4).abs() < 1e-6);
            let arsenal = courtyard(UpgradeKind::Arsenal);
            assert!((received(&arsenal, 0, 1).multipliers.damage - 2.25).abs() < 1e-6);
            let trophies = received(&courtyard(UpgradeKind::Trophies), 0, 1).trophies;
            assert_eq!(kill_count(trophies, &Balance::default().board.upgrades), 3);
            let mut broken = forge.clone();
            broken.swap(Lot::new(0, 1), Lot::new(0, 0));
            assert!((received(&broken, 1, 2).damage - 0.25).abs() < 1e-6);
            let mut raised = forge;
            raised.raise_plan(PlanKind::Courtyard);
            assert!((received(&raised, 1, 2).damage - 0.75).abs() < 1e-6);
        }

        #[test]
        fn the_courtyard_repeats_the_returns_of_the_legion() {
            let mut board = courtyard(UpgradeKind::Graveyard);
            board.transform(MIDDLE, Fusion::MartyrLegion);
            assert_eq!(received(&board, 1, 2).revives, 6);
        }

        #[test]
        fn the_arena_of_a_courtyard_doubles_the_bonus_and_counts_each_kill_once() {
            use crate::board::influence::arenas_reaching;
            let mut board = courtyard(UpgradeKind::Arena);
            board.feed_upgrade(MIDDLE, 100);
            assert!((received(&board, 1, 2).damage - 0.2).abs() < 1e-6);
            assert_eq!(arenas_reaching(&board, Lot::new(1, 2)), vec![MIDDLE]);
        }

        #[test]
        fn a_forge_in_a_courtyard_arms_the_squad_twice() {
            let mut sim = planning(courtyard(UpgradeKind::Forge));
            battle(&mut sim);
            let (boost, ..) = fielded(&mut sim, Lot::new(1, 2))[0];
            assert!((boost.damage - 0.5).abs() < 1e-6);
            let board = sim.resource::<Board>();
            let squad = squad_for(&board, Lot::new(1, 2), &Balance::default().board);
            assert_eq!(squad.map(|squad| squad.boost.damage), Some(boost.damage));
        }
    }
}
