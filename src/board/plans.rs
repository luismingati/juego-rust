use std::collections::BTreeSet;

use crate::board::influence::UpgradeKind;
use crate::board::{Board, ConstructionKind, Lot, cross};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlanKind {
    Row,
    Square,
    Garrison,
    Courtyard,
}

impl PlanKind {
    pub const COUNT: usize = 4;
    pub const ALL: [Self; Self::COUNT] =
        [Self::Row, Self::Square, Self::Garrison, Self::Courtyard];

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
    board.construction(lot).map(|construction| construction.kind)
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
mod tests {
    use super::*;
    use crate::board::Construction;
    use crate::board::levels::Specialization;
    use crate::cards::fusions::Fusion;
    use bevy::math::UVec2;

    fn sketch(rows: &[&str]) -> Board {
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
        assert!(PlanKind::ALL.iter().all(|kind| board.plan_level(*kind) == 0));
        board.raise_plan(PlanKind::Square);
        board.raise_plan(PlanKind::Square);
        board.expand();
        assert_eq!(board.plan_level(PlanKind::Square), 2);
        assert_eq!(board.plan_level(PlanKind::Row), 0);
    }
}
