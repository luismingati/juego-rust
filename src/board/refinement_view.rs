use bevy::prelude::*;

use crate::board::refinements::{
    ChooseRefinement, Refinement, RefinementBalance, RefinementSlot, closed_refinement,
    pending_refinement, refinement_text,
};
use crate::board::specialization_view::SpecializationOfferSet;
use crate::board::view::construction_image_path;
use crate::board::{Board, Construction, ConstructionKind, Lot};
use crate::core::balance::Balance;
use crate::meta::house_rules::HouseRule;
use crate::meta::loadout::RunLoadout;
use crate::rounds::RunPhase;
use crate::rounds::decisions::PendingDecision;
use crate::ui::choice_view::{
    ChoiceMade, ChoiceOffer, ChoiceOption, ChoiceReveal, ChoiceScreenSet, PendingChoice,
    offer_choice,
};
use crate::ui::hand_view::CardArt;

pub struct RefinementViewPlugin;

impl Plugin for RefinementViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (offer_refinement, pick_refinement)
                .after(SpecializationOfferSet)
                .before(ChoiceScreenSet),
        );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("refine")
        {
            app.add_systems(Update, run_refine_demo.before(SpecializationOfferSet));
        }
    }
}

pub fn refinement_title(kind: ConstructionKind) -> String {
    format!(
        "{} chegou ao nível 2: escolha um Aprimoramento",
        kind.name()
    )
}

fn refinement_choices(
    phase: RunPhase,
    board: &Board,
) -> Option<(Lot, Construction, [Refinement; 2])> {
    (phase == RunPhase::Planning)
        .then(|| pending_refinement(board))
        .flatten()
}

pub fn refinement_offer(
    phase: RunPhase,
    board: &Board,
    balance: &RefinementBalance,
    rule: HouseRule,
) -> Option<ChoiceOffer> {
    let (_, construction, options) = refinement_choices(phase, board)?;
    Some(ChoiceOffer {
        ribbon: "Aprimoramento".into(),
        title: refinement_title(construction.kind),
        badge: "Nível 2".into(),
        hint: PendingDecision::Refinement.hint().into(),
        options: options
            .iter()
            .map(|refinement| ChoiceOption {
                hint: None,
                closed: closed_refinement(*refinement, rule),
                name: refinement.name().into(),
                text: refinement_text(*refinement, construction.kind, balance),
                art: CardArt::image(construction_image_path(construction.kind)),
                notes: Vec::new(),
            })
            .collect(),
    })
}

pub fn picked_refinement(
    phase: RunPhase,
    board: &Board,
    option: usize,
) -> Option<ChooseRefinement> {
    let (lot, _, options) = refinement_choices(phase, board)?;
    let refinement = *options.get(option)?;
    Some(ChooseRefinement { lot, refinement })
}

fn offer_refinement(
    phase: Res<State<RunPhase>>,
    board: Res<Board>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut pending: ResMut<PendingChoice>,
) {
    if !board.is_changed() && !phase.is_changed() {
        return;
    }
    offer_choice(
        &mut pending,
        PendingDecision::Refinement,
        refinement_offer(
            *phase.get(),
            &board,
            &balance.board.refinements,
            loadout.rule(),
        ),
    );
}

fn pick_refinement(
    phase: Res<State<RunPhase>>,
    board: Res<Board>,
    mut picks: MessageReader<ChoiceMade>,
    mut choices: MessageWriter<ChooseRefinement>,
) {
    let options = picks
        .read()
        .filter_map(|pick| pick.option_of(PendingDecision::Refinement));
    for option in options {
        if let Some(choice) = picked_refinement(*phase.get(), &board, option) {
            choices.write(choice);
        }
    }
}

const DEMO_FRAME: u32 = 30;

fn run_refine_demo(
    mut frame: Local<u32>,
    phase: Res<State<RunPhase>>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut board: ResMut<Board>,
    mut reveal: ResMut<ChoiceReveal>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    let archery = Construction {
        refinement: RefinementSlot::Offered([Refinement::Cadence, Refinement::Reach]),
        ..Construction::at_level(ConstructionKind::Archery, 2)
    };
    board.place(Lot::new(0, 2), archery);
    if let Some(offer) = refinement_offer(
        *phase.get(),
        &board,
        &balance.board.refinements,
        loadout.rule(),
    ) {
        *reveal = ChoiceReveal::settled(&offer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::levels::pending_specialization;
    use crate::board::specialization_view::{picked_specialization, specialization_offer};

    fn offered(kind: ConstructionKind, level: u8, pair: [Refinement; 2]) -> Construction {
        Construction {
            refinement: RefinementSlot::Offered(pair),
            ..Construction::at_level(kind, level)
        }
    }

    #[test]
    fn a_pending_tower_offers_its_two_rolled_refinements() {
        let mut board = Board::starting();
        board.place(
            Lot::new(0, 0),
            offered(
                ConstructionKind::Tower,
                2,
                [Refinement::Reach, Refinement::Damage],
            ),
        );
        let balance = RefinementBalance::default();
        let offer = refinement_offer(RunPhase::Planning, &board, &balance, HouseRule::default())
            .expect("offer");
        assert_eq!(offer.ribbon, "Aprimoramento");
        assert_eq!(offer.badge, "Nível 2");
        assert_eq!(
            offer.title,
            "Torre chegou ao nível 2: escolha um Aprimoramento"
        );
        let options: Vec<_> = offer
            .options
            .iter()
            .map(|option| (option.name.as_str(), option.text.as_str()))
            .collect();
        assert_eq!(
            options,
            [
                ("Alcance longo", "+20% de alcance"),
                ("Fio afiado", "+20% de dano")
            ]
        );
        assert_eq!(
            refinement_offer(RunPhase::Battle, &board, &balance, HouseRule::default()),
            None
        );
        assert_eq!(
            picked_refinement(RunPhase::Planning, &board, 0),
            Some(ChooseRefinement {
                lot: Lot::new(0, 0),
                refinement: Refinement::Reach,
            })
        );
        assert_eq!(picked_refinement(RunPhase::Planning, &board, 2), None);
    }

    #[test]
    fn the_refinement_screen_comes_before_the_specialization_screen() {
        let mut board = Board::starting();
        board.place(
            Lot::new(0, 0),
            offered(
                ConstructionKind::Archery,
                3,
                [Refinement::Cadence, Refinement::Reach],
            ),
        );
        assert!(pending_specialization(&board).is_some());
        assert_eq!(specialization_offer(RunPhase::Planning, &board), None);
        assert_eq!(picked_specialization(RunPhase::Planning, &board, 0), None);
        let balance = RefinementBalance::default();
        assert!(
            refinement_offer(RunPhase::Planning, &board, &balance, HouseRule::default()).is_some()
        );
    }
}
