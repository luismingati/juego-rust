use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::rounds::RunPhase;
use crate::rounds::decisions::PendingDecision;
use crate::rounds::trait_choice::{ChooseTrait, TraitChoice};
use crate::rounds::traits::TraitBalance;
use crate::ui::choice_view::{
    ChoiceMade, ChoiceOffer, ChoiceOption, ChoiceScreenSet, PendingChoice, offer_choice,
};
use crate::ui::hand_view::CardArt;
use crate::ui::wave_preview::trait_label;

pub struct TraitChoiceViewPlugin;

impl Plugin for TraitChoiceViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (offer_trait_screen, pick_trait).before(ChoiceScreenSet),
        );
    }
}

pub fn trait_offer(
    phase: RunPhase,
    choice: &TraitChoice,
    balance: &TraitBalance,
) -> Option<ChoiceOffer> {
    let options = choice.options.filter(|_| phase == RunPhase::Planning)?;
    Some(ChoiceOffer {
        ribbon: "Traço permanente".into(),
        title: "Os inimigos ficam mais fortes: escolha a desvantagem".into(),
        badge: "Permanente".into(),
        hint: PendingDecision::Trait.hint().into(),
        options: options
            .iter()
            .map(|wave_trait| ChoiceOption {
                closed: None,
                hint: None,
                name: trait_label(*wave_trait),
                text: wave_trait.rule(balance),
                art: CardArt::image(wave_trait.icon_path()),
                notes: Vec::new(),
            })
            .collect(),
    })
}

fn offer_trait_screen(
    phase: Res<State<RunPhase>>,
    choice: Res<TraitChoice>,
    balance: Res<Balance>,
    mut pending: ResMut<PendingChoice>,
) {
    if !choice.is_changed() && !phase.is_changed() {
        return;
    }
    offer_choice(
        &mut pending,
        PendingDecision::Trait,
        trait_offer(*phase.get(), &choice, &balance.traits),
    );
}

fn pick_trait(mut picks: MessageReader<ChoiceMade>, mut choices: MessageWriter<ChooseTrait>) {
    for pick in picks.read() {
        if let Some(option) = pick.option_of(PendingDecision::Trait) {
            choices.write(ChooseTrait { option });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounds::traits::WaveTrait;

    fn offer(phase: RunPhase, choice: TraitChoice) -> Option<ChoiceOffer> {
        trait_offer(phase, &choice, &TraitBalance::default())
    }

    #[test]
    fn the_screen_shows_the_name_and_the_rule_of_both_traits() {
        let choice = TraitChoice::offering([WaveTrait::Swift, WaveTrait::Profane]);
        let shown = offer(RunPhase::Planning, choice).expect("offer");
        assert_eq!(
            shown.hint,
            "Escolha o Traço: nada mais pode ser feito antes da resposta"
        );
        let options: Vec<_> = shown
            .options
            .iter()
            .map(|option| (option.name.as_str(), option.text.as_str()))
            .collect();
        assert_eq!(
            options,
            [
                ("Onda Veloz", "Inimigos andam e atacam 25% mais rápido"),
                ("Onda Profana", "Suas tropas recebem só 50% da cura"),
            ]
        );
    }

    #[test]
    fn the_screen_only_opens_in_planning_with_a_pending_choice() {
        let choice = TraitChoice::offering([WaveTrait::Swift, WaveTrait::Profane]);
        assert_eq!(offer(RunPhase::Spoils, choice), None);
        assert_eq!(offer(RunPhase::Planning, TraitChoice::default()), None);
    }
}
