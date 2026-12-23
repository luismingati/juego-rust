use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::meta::omens::{Omen, OmenAnswer, OmenBalance, OmenChoice};
use crate::rounds::RunPhase;
use crate::rounds::decisions::PendingDecision;
use crate::ui::choice_view::{
    ChoiceDeclined, ChoiceMade, ChoiceOffer, ChoiceOption, ChoiceScreenSet, PendingChoice,
    offer_choice,
};
use crate::ui::hand_view::CardArt;

pub struct OmenViewPlugin;

impl Plugin for OmenViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (offer_omen_screen, answer_from_screen).before(ChoiceScreenSet),
        );
    }
}

pub fn omen_art(omen: Omen) -> CardArt {
    match omen {
        Omen::GoldRush => {
            CardArt::image("tiny_swords/Terrain/Resources/Gold/Gold Resource/Gold_Resource.png")
        }
        Omen::Tide => CardArt::frame(
            "tiny_swords/Particle FX/Water Splash.png",
            [576.0, 0.0, 768.0, 192.0],
        ),
        Omen::Firstborn => CardArt::image("tiny_swords/Buildings/Yellow Buildings/Barracks.png"),
        Omen::NoReturn => CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_09.png"),
        Omen::Blindfold => {
            CardArt::image("tiny_swords/UI Elements/UI Elements/Human Avatars/Avatars_23.png")
        }
        Omen::SecondLife => CardArt::frame(
            "tiny_swords/Units/Blue Units/Monk/Heal_Effect.png",
            [960.0, 0.0, 1152.0, 192.0],
        ),
        Omen::SmallRealm => CardArt::frame(
            "tiny_swords/Terrain/Tileset/Tilemap_color1.png",
            [0.0, 0.0, 192.0, 192.0],
        ),
        Omen::Storm => CardArt::frame(
            "tiny_swords/Particle FX/Explosion_01.png",
            [576.0, 0.0, 768.0, 192.0],
        ),
    }
}

pub fn omen_offer(
    phase: RunPhase,
    choice: &OmenChoice,
    balance: &OmenBalance,
) -> Option<ChoiceOffer> {
    if phase != RunPhase::Planning || !choice.pending() {
        return None;
    }
    let options = choice
        .options
        .iter()
        .map(|omen| ChoiceOption {
            name: omen.name().into(),
            text: omen.rule(balance),
            art: omen_art(*omen),
            notes: Vec::new(),
            hint: None,
            closed: None,
        })
        .collect();
    Some(ChoiceOffer {
        ribbon: "Presságio".into(),
        title: "Escolha uma regra para a run inteira, ou recuse. Depois vem a primeira Mão.".into(),
        badge: "Run inteira".into(),
        hint: PendingDecision::Omen.hint().into(),
        options,
    })
}

fn offer_omen_screen(
    phase: Res<State<RunPhase>>,
    choice: Res<OmenChoice>,
    balance: Res<Balance>,
    mut pending: ResMut<PendingChoice>,
) {
    if choice.is_changed() || phase.is_changed() {
        let offer = omen_offer(*phase.get(), &choice, &balance.omens);
        offer_choice(&mut pending, PendingDecision::Omen, offer);
    }
}

fn answer_from_screen(
    mut picks: MessageReader<ChoiceMade>,
    mut refusals: MessageReader<ChoiceDeclined>,
    mut answers: MessageWriter<OmenAnswer>,
) {
    let taken = picks
        .read()
        .filter_map(|pick| pick.option_of(PendingDecision::Omen))
        .map(OmenAnswer::Take);
    let declined = refusals
        .read()
        .filter(|declined| declined.0 == PendingDecision::Omen)
        .map(|_| OmenAnswer::Decline);
    answers.write_batch(taken.chain(declined));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_screen_shows_the_whole_rule_of_every_option_only_in_planning() {
        let balance = OmenBalance::default();
        let choice = OmenChoice {
            options: vec![Omen::GoldRush, Omen::Blindfold],
        };
        let offer = omen_offer(RunPhase::Planning, &choice, &balance).expect("oferta");
        let shown: Vec<(&str, &str)> = offer
            .options
            .iter()
            .map(|option| (option.name.as_str(), option.text.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                ("Febre do ouro", Omen::GoldRush.rule(&balance).as_str()),
                ("Olhos vendados", Omen::Blindfold.rule(&balance).as_str())
            ]
        );
        assert_eq!(omen_offer(RunPhase::Council, &choice, &balance), None);
        let answered = OmenChoice::default();
        assert_eq!(omen_offer(RunPhase::Planning, &answered, &balance), None);
    }

    #[test]
    fn the_buttons_of_the_screen_become_answers() {
        let mut app = App::new();
        app.add_message::<ChoiceMade>()
            .add_message::<ChoiceDeclined>()
            .add_message::<OmenAnswer>()
            .add_systems(Update, answer_from_screen);
        app.world_mut().write_message(ChoiceMade {
            origin: PendingDecision::Omen,
            option: 2,
        });
        app.world_mut().write_message(ChoiceMade {
            origin: PendingDecision::Trait,
            option: 1,
        });
        app.world_mut()
            .write_message(ChoiceDeclined(PendingDecision::Omen));
        app.update();
        let answers: Vec<OmenAnswer> = app
            .world_mut()
            .resource_mut::<Messages<OmenAnswer>>()
            .drain()
            .collect();
        assert_eq!(answers, [OmenAnswer::Take(2), OmenAnswer::Decline]);
    }
}
