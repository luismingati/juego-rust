use bevy::prelude::*;

use crate::board::doctrines::doctrine_options;
use crate::board::levels::{
    ChooseSpecialization, Specialization, pending_specialization, specialization_options,
};
use crate::board::refinements::pending_refinement;
use crate::board::view::construction_image_path;
use crate::board::{Board, Construction, ConstructionKind, Lot};
use crate::rounds::RunPhase;
use crate::rounds::decisions::PendingDecision;
use crate::ui::choice_view::{
    ChoiceMade, ChoiceNote, ChoiceOffer, ChoiceOption, ChoiceReveal, ChoiceScreenSet,
    PendingChoice, offer_choice,
};
use crate::ui::hand_view::CardArt;

pub struct SpecializationViewPlugin;

impl Plugin for SpecializationViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (offer_specialization, pick_specialization)
                .in_set(SpecializationOfferSet)
                .before(ChoiceScreenSet),
        );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("specialize")
        {
            app.add_systems(Update, run_specialize_demo.before(offer_specialization));
        }
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SpecializationOfferSet;

pub fn choice_title(kind: ConstructionKind) -> String {
    format!(
        "{} chegou ao nível 3: escolha uma Especialização",
        kind.name()
    )
}

pub fn awaiting_choice(phase: RunPhase, board: &Board) -> Option<(Lot, Construction)> {
    (phase == RunPhase::Planning && pending_refinement(board).is_none())
        .then(|| pending_specialization(board))
        .flatten()
}

fn specialization_choices(
    phase: RunPhase,
    board: &Board,
) -> Option<(Lot, Construction, [Specialization; 3])> {
    let (lot, construction) = awaiting_choice(phase, board)?;
    let options = specialization_options(construction.kind)?;
    Some((lot, construction, options))
}

pub fn specialization_offer(phase: RunPhase, board: &Board) -> Option<ChoiceOffer> {
    let (_, construction, options) = specialization_choices(phase, board)?;
    Some(ChoiceOffer {
        ribbon: "Especialização".into(),
        title: choice_title(construction.kind),
        badge: "Nível 3".into(),
        hint: PendingDecision::Specialization.hint().into(),
        options: options
            .iter()
            .map(|specialization| ChoiceOption {
                closed: None,
                hint: None,
                name: specialization.name().into(),
                text: specialization.text().into(),
                art: CardArt::image(construction_image_path(construction.kind)),
                notes: doctrine_notes(*specialization),
            })
            .collect(),
    })
}

fn doctrine_notes(specialization: Specialization) -> Vec<ChoiceNote> {
    doctrine_options(specialization)
        .into_iter()
        .map(|doctrine| ChoiceNote {
            title: format!("Doutrina: {}", doctrine.name()),
            text: doctrine.text().into(),
        })
        .collect()
}

pub fn picked_specialization(
    phase: RunPhase,
    board: &Board,
    option: usize,
) -> Option<ChooseSpecialization> {
    let (lot, _, options) = specialization_choices(phase, board)?;
    let specialization = *options.get(option)?;
    Some(ChooseSpecialization {
        lot,
        specialization,
    })
}

fn offer_specialization(
    phase: Res<State<RunPhase>>,
    board: Res<Board>,
    mut pending: ResMut<PendingChoice>,
) {
    if !board.is_changed() && !phase.is_changed() {
        return;
    }
    offer_choice(
        &mut pending,
        PendingDecision::Specialization,
        specialization_offer(*phase.get(), &board),
    );
}

fn pick_specialization(
    phase: Res<State<RunPhase>>,
    board: Res<Board>,
    mut picks: MessageReader<ChoiceMade>,
    mut choices: MessageWriter<ChooseSpecialization>,
) {
    let options = picks
        .read()
        .filter_map(|pick| pick.option_of(PendingDecision::Specialization));
    for option in options {
        if let Some(choice) = picked_specialization(*phase.get(), &board, option) {
            choices.write(choice);
        }
    }
}

const DEMO_FRAME: u32 = 30;

fn run_specialize_demo(
    mut frame: Local<u32>,
    phase: Res<State<RunPhase>>,
    mut board: ResMut<Board>,
    mut reveal: ResMut<ChoiceReveal>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    let lot = Lot::new(0, 2);
    board.place(lot, Construction::at_level(ConstructionKind::Archery, 3));
    if let Some(offer) = specialization_offer(*phase.get(), &board) {
        *reveal = ChoiceReveal::settled(&offer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_names_the_building_that_reached_level_three() {
        assert_eq!(
            choice_title(ConstructionKind::Archery),
            "Arquearia chegou ao nível 3: escolha uma Especialização"
        );
    }

    #[test]
    fn choice_only_opens_in_planning_with_a_pending_building() {
        let mut board = Board::starting();
        assert_eq!(awaiting_choice(RunPhase::Planning, &board), None);
        let tower = Construction::at_level(ConstructionKind::Tower, 3);
        board.place(Lot::new(0, 0), tower);
        assert_eq!(
            awaiting_choice(RunPhase::Planning, &board),
            Some((Lot::new(0, 0), tower))
        );
        assert_eq!(awaiting_choice(RunPhase::Battle, &board), None);
    }

    #[test]
    fn a_pending_archery_offers_its_three_specializations() {
        let mut board = Board::starting();
        board.place(
            Lot::new(0, 0),
            Construction::at_level(ConstructionKind::Archery, 3),
        );
        let offer = specialization_offer(RunPhase::Planning, &board).expect("offer");
        assert_eq!(offer.ribbon, "Especialização");
        assert_eq!(offer.badge, "Nível 3");
        let names: Vec<_> = offer
            .options
            .iter()
            .map(|option| option.name.as_str())
            .collect();
        assert_eq!(
            names,
            ["Flechas de fogo", "Flechas perfurantes", "Flechas de caça"]
        );
        assert_eq!(specialization_offer(RunPhase::Battle, &board), None);
    }

    #[test]
    fn picking_an_option_specializes_the_pending_building() {
        let mut board = Board::starting();
        board.place(
            Lot::new(0, 0),
            Construction::at_level(ConstructionKind::Archery, 3),
        );
        assert_eq!(
            picked_specialization(RunPhase::Planning, &board, 1),
            Some(ChooseSpecialization {
                lot: Lot::new(0, 0),
                specialization: Specialization::PiercingArrows,
            })
        );
        assert_eq!(
            picked_specialization(RunPhase::Planning, &board, 2),
            Some(ChooseSpecialization {
                lot: Lot::new(0, 0),
                specialization: Specialization::HuntingArrows,
            })
        );
        assert_eq!(picked_specialization(RunPhase::Planning, &board, 3), None);
    }
}
