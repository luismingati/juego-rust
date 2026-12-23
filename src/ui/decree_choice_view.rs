use bevy::prelude::*;

use crate::cards::card_text::card_text;
use crate::cards::decree_choice::{ChooseDecree, DecreeChoice, DecreeOrigin};
use crate::cards::decrees::Decree;
use crate::core::balance::Balance;
use crate::rounds::RunPhase;
use crate::rounds::decisions::PendingDecision;
use crate::ui::choice_view::{
    ChoiceMade, ChoiceOffer, ChoiceOption, ChoiceReveal, ChoiceScreenSet, PendingChoice,
    offer_choice,
};
use crate::ui::decrees_view::decree_art;

pub struct DecreeChoiceViewPlugin;

impl Plugin for DecreeChoiceViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (offer_decrees, pick_decree).before(ChoiceScreenSet));
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("elite-choice")
        {
            app.add_systems(Update, run_elite_choice_demo.before(offer_decrees));
        }
    }
}

pub fn decree_choice_title(origin: DecreeOrigin) -> &'static str {
    match origin {
        DecreeOrigin::Elite => "Vitória sobre a elite: escolha um Decreto",
        DecreeOrigin::Boss => "Vitória sobre o chefe: escolha um Decreto",
        DecreeOrigin::Chancery => "Chancelaria: escolha um Decreto",
    }
}

fn decree_choice_badge(origin: DecreeOrigin) -> &'static str {
    match origin {
        DecreeOrigin::Elite | DecreeOrigin::Boss => "Grátis",
        DecreeOrigin::Chancery => "Pago",
    }
}

pub fn decree_offer(
    phase: RunPhase,
    choice: &DecreeChoice,
    balance: &Balance,
) -> Option<ChoiceOffer> {
    let offered = phase == RunPhase::Planning && choice.pending();
    offered.then(|| ChoiceOffer {
        ribbon: "Decreto".into(),
        title: decree_choice_title(choice.origin).into(),
        badge: decree_choice_badge(choice.origin).into(),
        hint: PendingDecision::Decree.hint().into(),
        options: choice
            .options
            .iter()
            .map(|decree| ChoiceOption {
                closed: None,
                hint: None,
                name: decree.name().into(),
                text: card_text(decree.card(), balance),
                art: decree_art(*decree),
                notes: Vec::new(),
            })
            .collect(),
    })
}

pub fn picked_decree(
    phase: RunPhase,
    choice: &DecreeChoice,
    option: usize,
) -> Option<ChooseDecree> {
    let chosen = phase == RunPhase::Planning && choice.option(option).is_some();
    chosen.then_some(ChooseDecree { option })
}

fn offer_decrees(
    balance: Res<Balance>,
    phase: Res<State<RunPhase>>,
    choice: Res<DecreeChoice>,
    mut pending: ResMut<PendingChoice>,
) {
    if !choice.is_changed() && !phase.is_changed() {
        return;
    }
    offer_choice(
        &mut pending,
        PendingDecision::Decree,
        decree_offer(*phase.get(), &choice, &balance),
    );
}

fn pick_decree(
    phase: Res<State<RunPhase>>,
    choice: Res<DecreeChoice>,
    mut picks: MessageReader<ChoiceMade>,
    mut choices: MessageWriter<ChooseDecree>,
) {
    let options = picks
        .read()
        .filter_map(|pick| pick.option_of(PendingDecision::Decree));
    for option in options {
        if let Some(chosen) = picked_decree(*phase.get(), &choice, option) {
            choices.write(chosen);
        }
    }
}

const DEMO_FRAME: u32 = 30;
const DEMO_OPTIONS: [Decree; 3] = [Decree::ExplosiveDeath, Decree::Vanguard, Decree::Usury];

fn run_elite_choice_demo(
    mut frame: Local<u32>,
    balance: Res<Balance>,
    phase: Res<State<RunPhase>>,
    mut choice: ResMut<DecreeChoice>,
    mut reveal: ResMut<ChoiceReveal>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    *choice = DecreeChoice::offering(DEMO_OPTIONS);
    if let Some(offer) = decree_offer(*phase.get(), &choice, &balance) {
        *reveal = ChoiceReveal::settled(&offer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending() -> DecreeChoice {
        DecreeChoice::offering([Decree::Fury, Decree::Usury, Decree::Martyrs])
    }

    #[test]
    fn a_pending_choice_offers_its_three_decrees_for_free() {
        let offer =
            decree_offer(RunPhase::Planning, &pending(), &Balance::default()).expect("offer");
        assert_eq!(offer.ribbon, "Decreto");
        assert_eq!(offer.badge, "Grátis");
        assert_eq!(
            offer.hint,
            "Escolha o Decreto: nada mais pode ser feito antes da resposta"
        );
        let options: Vec<_> = offer
            .options
            .iter()
            .map(|option| (option.name.as_str(), option.text.as_str()))
            .collect();
        assert_eq!(
            options,
            [
                ("Fúria", "Tropas abaixo de 50% de vida batem mais"),
                ("Usura", "Teto de Juros maior"),
                ("Mártires", Decree::Martyrs.card().def().text),
            ]
        );
        assert_eq!(offer.options[1].art, decree_art(Decree::Usury));
    }

    #[test]
    fn the_title_names_who_fell() {
        let title = |choice: DecreeChoice| {
            decree_offer(RunPhase::Planning, &choice, &Balance::default())
                .unwrap()
                .title
        };
        assert_eq!(
            title(pending()),
            "Vitória sobre a elite: escolha um Decreto"
        );
        assert_eq!(
            title(pending().from(DecreeOrigin::Boss)),
            "Vitória sobre o chefe: escolha um Decreto"
        );
    }

    #[test]
    fn the_screen_only_opens_in_planning_with_a_pending_choice() {
        assert_eq!(
            decree_offer(RunPhase::Spoils, &pending(), &Balance::default()),
            None
        );
        assert_eq!(
            decree_offer(RunPhase::Battle, &pending(), &Balance::default()),
            None
        );
        assert_eq!(
            decree_offer(
                RunPhase::Planning,
                &DecreeChoice::default(),
                &Balance::default()
            ),
            None
        );
    }

    #[test]
    fn picking_an_option_answers_the_pending_choice() {
        assert_eq!(
            picked_decree(RunPhase::Planning, &pending(), 2),
            Some(ChooseDecree { option: 2 })
        );
        assert_eq!(picked_decree(RunPhase::Planning, &pending(), 3), None);
        assert_eq!(picked_decree(RunPhase::Spoils, &pending(), 0), None);
        assert_eq!(
            picked_decree(RunPhase::Planning, &DecreeChoice::default(), 0),
            None
        );
    }
}
