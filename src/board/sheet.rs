use bevy::prelude::*;

use crate::board::influence::{AreaShape, UpgradeBalance, UpgradeKind, area_lots};
use crate::board::{Board, ConstructionKind, Lot, PlacedUpgrade};
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;

#[derive(Clone, Debug, PartialEq)]
pub enum LotSheet {
    Upgrade(UpgradeSheet),
}

impl LotSheet {
    pub fn lines(&self) -> Vec<String> {
        match self {
            Self::Upgrade(sheet) => vec![sheet.title(), sheet.reach()],
        }
    }

    pub fn area(&self) -> &[Lot] {
        match self {
            Self::Upgrade(sheet) => &sheet.area,
        }
    }

    pub fn marked(&self) -> &[Lot] {
        match self {
            Self::Upgrade(sheet) => &sheet.affected,
        }
    }
}

pub fn lot_sheet(board: &Board, lot: Lot, balance: &Balance) -> Option<LotSheet> {
    upgrade_sheet(board, lot, &balance.board.upgrades).map(LotSheet::Upgrade)
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpgradeSheet {
    pub kind: UpgradeKind,
    pub legendary: Option<Fusion>,
    pub shape: AreaShape,
    pub effect: String,
    pub area: Vec<Lot>,
    pub affected: Vec<Lot>,
}

impl UpgradeSheet {
    pub fn title(&self) -> String {
        let name = self.legendary.map_or(self.kind.name(), Fusion::name);
        format!("{} · {} · {}", name, self.shape.label(), self.effect)
    }

    pub fn reach(&self) -> String {
        match self.affected.len() {
            0 => "sem construções afetadas".to_string(),
            1 => "afetando 1 construção".to_string(),
            count => format!("afetando {count} construções"),
        }
    }
}

fn percent(fraction: f32) -> String {
    format!("+{}%", (fraction * 100.0).round() as i32)
}

pub fn upgrade_effect(kind: UpgradeKind, balance: &UpgradeBalance) -> String {
    match kind {
        UpgradeKind::Forge => format!("{} de dano", percent(balance.forge_damage)),
        UpgradeKind::Banner => format!("{} de velocidade", percent(balance.banner_speed)),
        UpgradeKind::Altar => format!("regenera {} de vida/s", balance.altar_regen),
        UpgradeKind::Wall => format!("{} de vida", percent(balance.wall_health)),
        UpgradeKind::Graveyard => revives_effect(balance.graveyard_revives),
        UpgradeKind::Workshop => format!("{} de cadência", percent(balance.workshop_cadence)),
        UpgradeKind::Lighthouse => format!("{} de alcance", percent(balance.lighthouse_range)),
        UpgradeKind::Treasury => format!("+{} de ouro por abate", balance.treasury_bounty),
    }
}

fn revives_effect(revives: u32) -> String {
    match revives {
        1 => "tropas voltam 1 vez".to_string(),
        revives => format!("tropas voltam {revives} vezes"),
    }
}

pub fn placed_upgrade_effect(placed: PlacedUpgrade, balance: &UpgradeBalance) -> String {
    match (placed.kind, placed.legendary) {
        (UpgradeKind::Graveyard, Some(Fusion::MartyrLegion)) => {
            revives_effect(balance.legion_revives)
        }
        (kind, _) => upgrade_effect(kind, balance),
    }
}

pub fn benefits_from(construction: ConstructionKind, upgrade: UpgradeKind) -> bool {
    match construction {
        ConstructionKind::Tower => matches!(
            upgrade,
            UpgradeKind::Forge | UpgradeKind::Workshop | UpgradeKind::Lighthouse
        ),
        kind => kind.troop().is_some(),
    }
}

pub fn upgrade_sheet(board: &Board, lot: Lot, balance: &UpgradeBalance) -> Option<UpgradeSheet> {
    let placed = board.placed_upgrade(lot)?;
    let kind = placed.kind;
    let area = area_lots(kind.shape(), lot, board.size());
    let affected = area
        .iter()
        .copied()
        .filter(|lot| {
            board
                .construction(*lot)
                .is_some_and(|construction| benefits_from(construction.kind, kind))
        })
        .collect();
    Some(UpgradeSheet {
        kind,
        legendary: placed.legendary,
        shape: kind.shape(),
        effect: placed_upgrade_effect(placed, balance),
        area,
        affected,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Construction, ConstructionKind};
    use crate::cards::fusions::Fusion;

    fn board_with_forge() -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(Lot::new(1, 1), UpgradeKind::Forge);
        board.place(
            Lot::new(0, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place(Lot::new(1, 0), Construction::new(ConstructionKind::Archery));
        board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Lancery));
        board
    }

    #[test]
    fn forge_sheet_lists_its_cross_and_the_buildings_inside_it() {
        let sheet = upgrade_sheet(
            &board_with_forge(),
            Lot::new(1, 1),
            &UpgradeBalance::default(),
        )
        .expect("forge sheet");
        assert_eq!(sheet.kind, UpgradeKind::Forge);
        assert_eq!(sheet.shape, AreaShape::Cross);
        assert_eq!(sheet.effect, "+25% de dano");
        let mut area = sheet.area.clone();
        area.sort();
        assert_eq!(
            area,
            vec![
                Lot::new(0, 1),
                Lot::new(1, 0),
                Lot::new(1, 2),
                Lot::new(2, 1)
            ]
        );
        let mut affected = sheet.affected.clone();
        affected.sort();
        assert_eq!(affected, vec![Lot::new(0, 1), Lot::new(1, 0)]);
    }

    #[test]
    fn lot_sheet_of_an_upgrade_highlights_its_area_and_marks_the_affected() {
        let sheet =
            lot_sheet(&board_with_forge(), Lot::new(1, 1), &Balance::default()).expect("lot sheet");
        assert_eq!(
            sheet.lines(),
            vec!["Forja · Cruz · +25% de dano", "afetando 2 construções"]
        );
        assert_eq!(sheet.area().len(), 4);
        assert_eq!(sheet.marked().len(), 2);
        assert_eq!(
            lot_sheet(&board_with_forge(), Lot::new(2, 2), &Balance::default()),
            None
        );
    }

    #[test]
    fn a_transformed_graveyard_shows_its_legendary_and_its_stronger_effect() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        board.place(
            Lot::new(1, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.transform(Lot::new(0, 0), Fusion::MartyrLegion);
        let sheet = lot_sheet(&board, Lot::new(0, 0), &Balance::default()).expect("legion sheet");
        assert_eq!(
            sheet.lines(),
            vec![
                "Legião dos Mártires · Anel · tropas voltam 3 vezes",
                "afetando 1 construção"
            ]
        );
    }

    #[test]
    fn sheet_reads_like_the_card_and_counts_affected_buildings() {
        let sheet = upgrade_sheet(
            &board_with_forge(),
            Lot::new(1, 1),
            &UpgradeBalance::default(),
        )
        .expect("forge sheet");
        assert_eq!(sheet.title(), "Forja · Cruz · +25% de dano");
        assert_eq!(sheet.reach(), "afetando 2 construções");
    }

    #[test]
    fn only_upgrade_lots_have_an_upgrade_sheet() {
        let board = board_with_forge();
        let balance = UpgradeBalance::default();
        assert_eq!(upgrade_sheet(&board, Lot::new(0, 1), &balance), None);
        assert_eq!(upgrade_sheet(&board, Lot::new(2, 2), &balance), None);
    }

    #[test]
    fn buildings_that_ignore_the_effect_are_not_counted() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(Lot::new(1, 1), UpgradeKind::Banner);
        board.place(Lot::new(0, 1), Construction::new(ConstructionKind::Tower));
        board.place(Lot::new(2, 1), Construction::new(ConstructionKind::Market));
        let sheet = upgrade_sheet(&board, Lot::new(1, 1), &UpgradeBalance::default())
            .expect("banner sheet");
        assert!(sheet.affected.is_empty());
        assert_eq!(sheet.reach(), "sem construções afetadas");
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Lighthouse);
        board.place(
            Lot::new(1, 2),
            Construction::new(ConstructionKind::Monastery),
        );
        let lighthouse = upgrade_sheet(&board, Lot::new(1, 0), &UpgradeBalance::default())
            .expect("lighthouse sheet");
        assert_eq!(lighthouse.affected, vec![Lot::new(1, 2)]);
        assert_eq!(lighthouse.reach(), "afetando 1 construção");
    }

    #[test]
    fn every_upgrade_states_its_effect_from_the_balance() {
        let balance = UpgradeBalance::default();
        let effects: Vec<String> = UpgradeKind::ALL
            .iter()
            .map(|kind| upgrade_effect(*kind, &balance))
            .collect();
        assert_eq!(
            effects,
            vec![
                "+25% de dano",
                "+20% de velocidade",
                "regenera 3 de vida/s",
                "+40% de vida",
                "tropas voltam 1 vez",
                "+25% de cadência",
                "+25% de alcance",
                "+2 de ouro por abate",
            ]
        );
    }

    #[test]
    fn the_tower_only_takes_attack_upgrades() {
        let tower_upgrades: Vec<UpgradeKind> = UpgradeKind::ALL
            .into_iter()
            .filter(|kind| benefits_from(ConstructionKind::Tower, *kind))
            .collect();
        assert_eq!(
            tower_upgrades,
            vec![
                UpgradeKind::Forge,
                UpgradeKind::Workshop,
                UpgradeKind::Lighthouse
            ]
        );
        assert!(!benefits_from(ConstructionKind::House, UpgradeKind::Forge));
        assert!(benefits_from(
            ConstructionKind::Barracks,
            UpgradeKind::Treasury
        ));
    }
}
