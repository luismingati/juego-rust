use bevy::prelude::*;

use crate::board::Lot;
use crate::board::view::LotHighlights;
use crate::cards::CardId;
use crate::cards::card_text::card_text;
use crate::cards::decrees::Decree;
use crate::cards::seals::Seal;
use crate::meta::omens::Omen;
use crate::rounds::audience::offers::{Drawn, PactOffer, Realm, Step, Target, next_step};
use crate::rounds::audience::visitors::{Pact, Visitor, pact_terms};
use crate::rounds::audience::{AnswerAudience, Visit};
use crate::ui::decrees_view::decree_art;
use crate::ui::hand_view::{CardArt, card_art};
use crate::ui::wave_preview::trait_label;
use crate::units::Faction;

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct AudienceTable {
    pub aside: bool,
    pub option: Option<usize>,
    pub targets: Vec<Target>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Refuse,
    StepAside,
    Return,
    Back,
    Pick(usize),
    Aim(Target),
    Confirm,
}

impl Press {
    pub fn label(self) -> &'static str {
        match self {
            Self::Refuse => "Recusar",
            Self::StepAside => "Ver o reino",
            Self::Return => "Voltar à Audiência",
            Self::Back => "Voltar",
            Self::Confirm => "Confirmar",
            Self::Pick(_) | Self::Aim(_) => "Escolher",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SceneCard {
    pub badge: &'static str,
    pub name: String,
    pub art: CardArt,
    pub text: String,
    pub cost: Option<String>,
    pub press: Press,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Screen,
    Bar,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub stage: Stage,
    pub visitor: Visitor,
    pub title: String,
    pub cards: Vec<SceneCard>,
    pub buttons: Vec<Press>,
    pub targets: Vec<Target>,
    pub highlights: LotHighlights,
}

fn faction_art(faction: Faction) -> CardArt {
    const CROP: [f32; 4] = [48.0, 40.0, 144.0, 152.0];
    let path = match faction {
        Faction::Blue => "tiny_swords/Units/Blue Units/Warrior/Warrior_Idle.png",
        Faction::Red => "tiny_swords/Units/Red Units/Warrior/Warrior_Idle.png",
        Faction::Yellow => "tiny_swords/Units/Yellow Units/Warrior/Warrior_Idle.png",
        Faction::Purple => "tiny_swords/Units/Purple Units/Warrior/Warrior_Idle.png",
        Faction::Black => "tiny_swords/Units/Black Units/Warrior/Warrior_Idle.png",
    };
    CardArt::frame(path, CROP)
}

fn pact_art(offer: &PactOffer) -> CardArt {
    match offer.pact {
        Pact::WildDecree => decree_art(Decree::WarChronicle),
        Pact::RareShipment => card_art(CardId::Market),
        Pact::QuickSale => card_art(CardId::GoldChest),
        Pact::Loan => decree_art(Decree::Mercenaries),
        Pact::InterestDeed => decree_art(Decree::RoyalBank),
        Pact::LandGrant => card_art(CardId::Expand),
        Pact::SwornTroops => decree_art(Decree::Recruitment),
        Pact::StolenPower => match offer.drawn {
            Drawn::Power(card) => card_art(card),
            _ => card_art(CardId::WarCry),
        },
        Pact::Convalescence => card_art(CardId::DivineHeal),
        Pact::ProfaneAegis => decree_art(Decree::Aegis),
        Pact::Challenge => decree_art(Decree::Bloodthirst),
        Pact::LastingOmen => decree_art(Decree::Fury),
        Pact::MarkedLevels => decree_art(Decree::GreatWork),
        Pact::MarkedSquad => decree_art(Decree::Vanguard),
        Pact::Peace => faction_art(Faction::Red),
        Pact::War => faction_art(Faction::Purple),
        Pact::HotTemper => decree_art(Decree::MercyBlow),
        Pact::TwinReflection => card_art(CardId::Mirror),
        Pact::AnvilSeal => card_art(CardId::Forge),
        Pact::RaiseAndRaze => decree_art(Decree::Foundations),
    }
}

fn seal_art(seal: Seal) -> CardArt {
    match seal {
        Seal::Golden | Seal::Leased => card_art(CardId::GoldChest),
        Seal::Twin | Seal::Ephemeral => card_art(CardId::Mirror),
        Seal::Rooted => card_art(CardId::Expand),
    }
}

fn target_name(target: Target, realm: &Realm) -> String {
    match target {
        Target::Squad(lot) => realm
            .board
            .construction(lot)
            .map_or(String::new(), |construction| {
                format!("Esquadrão do Lote com {}", construction.kind.name())
            }),
        Target::Building(lot) => realm
            .board
            .construction(lot)
            .map_or(String::new(), |construction| {
                construction.kind.name().to_string()
            }),
        Target::Upgrade(lot) => realm
            .board
            .upgrade(lot)
            .map_or(String::new(), |upgrade| upgrade.name().to_string()),
        Target::Seal(seal) => seal.name().to_string(),
        Target::Faction(faction) => format!("Facção {}", faction.name()),
        Target::Trait(wave_trait) => trait_label(wave_trait),
        Target::Decree(decree) => decree.name().to_string(),
    }
}

fn target_card(target: Target, pact: Pact, realm: &Realm) -> Option<SceneCard> {
    let (badge, art, text) = match target {
        Target::Squad(_) | Target::Building(_) | Target::Upgrade(_) => return None,
        Target::Seal(seal) => (
            "Selo",
            seal_art(seal),
            seal.rule(&realm.balance.cards.seals),
        ),
        Target::Faction(faction) => (
            "Facção",
            faction_art(faction),
            match pact {
                Pact::War => "Vem mais forte e deixa uma carta do conjunto",
                _ => "Some do Espólio até o fim da run",
            }
            .to_string(),
        ),
        Target::Trait(wave_trait) => (
            "Permanente",
            CardArt::image(wave_trait.icon_path()),
            wave_trait.rule(&realm.balance.traits),
        ),
        Target::Decree(decree) => (
            "Grátis",
            decree_art(decree),
            card_text(decree.card(), realm.balance),
        ),
    };
    Some(SceneCard {
        badge,
        name: target_name(target, realm),
        art,
        text,
        cost: None,
        press: Press::Aim(target),
    })
}

fn hidden_cost(offer: &PactOffer, realm: &Realm) -> Option<String> {
    let blindfolded = realm.loadout.has_omen(Omen::Blindfold);
    let drawn_traits = matches!(offer.pact, Pact::WildDecree | Pact::Challenge);
    (blindfolded && drawn_traits).then(|| match offer.traits().len() {
        1 => "A Onda de hoje ganha 1 Traço escondido".to_string(),
        count => format!("A Onda de hoje ganha {count} Traços escondidos"),
    })
}

fn pact_card(index: usize, offer: &PactOffer, realm: &Realm) -> SceneCard {
    let terms = pact_terms(offer, realm.seer_day, realm.balance);
    SceneCard {
        badge: "Pacto",
        name: offer.pact.name().to_string(),
        art: pact_art(offer),
        text: terms.gain,
        cost: Some(hidden_cost(offer, realm).unwrap_or(terms.cost)),
        press: Press::Pick(index),
    }
}

fn drawn_lots(visit: &Visit) -> LotHighlights {
    let lots = |index: usize| {
        visit
            .offers
            .get(index)
            .map_or(Vec::new(), |offer| offer.lots().to_vec())
    };
    LotHighlights {
        marked: lots(0),
        area: lots(1),
        ..default()
    }
}

fn kingdom_title(visit: &Visit) -> String {
    let marks: Vec<String> = visit
        .offers
        .iter()
        .zip(["dourado", "verde"])
        .filter(|(offer, _)| !offer.lots().is_empty())
        .map(|(offer, color)| format!("{}: contorno {color}", offer.pact.name()))
        .collect();
    match marks.is_empty() {
        true => format!("{} espera a sua resposta", visit.visitor.name()),
        false => marks.join(" · "),
    }
}

fn step_scene(visitor: Visitor, offer: &PactOffer, step: &Step, realm: &Realm) -> Scene {
    let lots: Vec<Lot> = step
        .targets
        .iter()
        .filter_map(|target| target.lot())
        .collect();
    Scene {
        stage: match step.on_the_board() {
            true => Stage::Bar,
            false => Stage::Screen,
        },
        visitor,
        title: step.title.to_string(),
        cards: step
            .targets
            .iter()
            .filter_map(|target| target_card(*target, offer.pact, realm))
            .collect(),
        buttons: vec![Press::Back],
        targets: step.targets.clone(),
        highlights: LotHighlights {
            valid: lots,
            marked: offer.lots().to_vec(),
            ..default()
        },
    }
}

fn confirm_scene(visitor: Visitor, offer: &PactOffer, targets: &[Target], realm: &Realm) -> Scene {
    let names: Vec<String> = targets
        .iter()
        .map(|target| target_name(*target, realm))
        .collect();
    Scene {
        stage: Stage::Bar,
        visitor,
        title: format!("{}: {}", offer.pact.name(), names.join(" e ")),
        cards: Vec::new(),
        buttons: vec![Press::Confirm, Press::Back],
        targets: Vec::new(),
        highlights: LotHighlights {
            marked: targets.iter().filter_map(|target| target.lot()).collect(),
            ..default()
        },
    }
}

pub fn scene(visit: &Visit, table: &AudienceTable, realm: &Realm) -> Scene {
    let visitor = visit.visitor;
    let Some(offer) = table.option.and_then(|option| visit.offers.get(option)) else {
        let buttons = match table.aside {
            true => vec![Press::Return],
            false => vec![Press::Refuse, Press::StepAside],
        };
        return Scene {
            stage: match table.aside {
                true => Stage::Bar,
                false => Stage::Screen,
            },
            visitor,
            title: match table.aside {
                true => kingdom_title(visit),
                false => visitor.greeting().to_string(),
            },
            cards: visit
                .offers
                .iter()
                .enumerate()
                .filter(|_| !table.aside)
                .map(|(index, offer)| pact_card(index, offer, realm))
                .collect(),
            buttons,
            targets: Vec::new(),
            highlights: drawn_lots(visit),
        };
    };
    match next_step(offer, &table.targets, realm) {
        Some(step) => step_scene(visitor, offer, &step, realm),
        None => confirm_scene(visitor, offer, &table.targets, realm),
    }
}

pub fn respond(
    press: Press,
    table: &mut AudienceTable,
    visit: &Visit,
    realm: &Realm,
) -> Option<AnswerAudience> {
    match press {
        Press::Refuse => return Some(AnswerAudience::Refuse),
        Press::StepAside => table.aside = true,
        Press::Return => table.aside = false,
        Press::Back => {
            if table.targets.pop().is_none() {
                table.option = None;
            }
        }
        Press::Pick(option) => {
            let offer = visit.offers.get(option)?;
            if next_step(offer, &[], realm).is_none() {
                return Some(AnswerAudience::Accept {
                    option,
                    targets: Vec::new(),
                });
            }
            table.option = Some(option);
        }
        Press::Aim(target) => {
            let offer = visit.offers.get(table.option?)?;
            let step = next_step(offer, &table.targets, realm)?;
            if step.targets.contains(&target) {
                table.targets.push(target);
            }
        }
        Press::Confirm => {
            return Some(AnswerAudience::Accept {
                option: table.option?,
                targets: table.targets.clone(),
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meta::loadout::RunLoadout;
    use crate::rounds::audience::offers::tests::Court;

    fn deserter(court: &Court) -> Visit {
        court.visit(&[Pact::SwornTroops, Pact::StolenPower])
    }

    fn squad(court: &Court) -> Target {
        Target::Squad(court.board.center())
    }

    #[test]
    fn a_pact_without_targets_is_struck_at_once_and_refusing_answers_no() {
        let court = Court::default();
        let visit = deserter(&court);
        let mut table = AudienceTable::default();
        let mut press = |press| respond(press, &mut table, &visit, &court.realm());
        assert_eq!(press(Press::Refuse), Some(AnswerAudience::Refuse));
        let struck = AnswerAudience::Accept {
            option: 1,
            targets: Vec::new(),
        };
        assert_eq!(press(Press::Pick(1)), Some(struck));
    }

    #[test]
    fn blindfolded_the_pact_tells_how_many_traits_come_but_not_which() {
        let court = |omen| Court {
            loadout: RunLoadout {
                omen,
                ..RunLoadout::default()
            },
            ..Court::default()
        };
        let costs = |omen| {
            let court = court(omen);
            let visit = court.visit(&[Pact::WildDecree, Pact::Challenge]);
            let table = AudienceTable::default();
            scene(&visit, &table, &court.realm())
                .cards
                .into_iter()
                .filter_map(|card| card.cost)
                .collect::<Vec<String>>()
        };
        assert_eq!(
            costs(Some(Omen::Blindfold)),
            [
                "A Onda de hoje ganha 1 Traço escondido",
                "A Onda de hoje ganha 2 Traços escondidos"
            ]
        );
        assert!(costs(None).iter().all(|cost| !cost.contains("escondido")));
    }

    #[test]
    fn the_target_is_chosen_on_the_board_and_only_the_confirmation_answers() {
        let court = Court::default();
        let visit = deserter(&court);
        let realm = court.realm();
        let mut table = AudienceTable::default();
        let target = squad(&court);
        assert_eq!(respond(Press::Pick(0), &mut table, &visit, &realm), None);
        let aiming = scene(&visit, &table, &realm);
        assert_eq!(aiming.stage, Stage::Bar);
        assert_eq!(aiming.highlights.valid, [court.board.center()]);
        assert_eq!(
            respond(Press::Aim(target), &mut table, &visit, &realm),
            None
        );
        assert_eq!(
            scene(&visit, &table, &realm).buttons,
            [Press::Confirm, Press::Back]
        );
        assert_eq!(
            respond(Press::Confirm, &mut table, &visit, &realm),
            Some(AnswerAudience::Accept {
                option: 0,
                targets: vec![target]
            })
        );
    }

    #[test]
    fn going_back_undoes_one_step_and_shows_the_same_offer() {
        let court = Court::default();
        let visit = court.visit(&[Pact::LastingOmen]);
        let realm = court.realm();
        let mut table = AudienceTable::default();
        let first = scene(&visit, &table, &realm);
        respond(Press::Pick(0), &mut table, &visit, &realm);
        let traits = scene(&visit, &table, &realm);
        assert_eq!(traits.cards.len(), 2);
        respond(traits.cards[0].press, &mut table, &visit, &realm);
        assert_eq!(scene(&visit, &table, &realm).cards.len(), 3);
        respond(Press::Back, &mut table, &visit, &realm);
        assert_eq!(scene(&visit, &table, &realm), traits);
        respond(Press::Back, &mut table, &visit, &realm);
        assert_eq!(scene(&visit, &table, &realm), first);
    }

    #[test]
    fn stepping_aside_leaves_a_bar_and_the_marks_of_the_seer() {
        let court = Court::default();
        let visit = court.visit(&[Pact::MarkedLevels, Pact::MarkedSquad]);
        let mut table = AudienceTable::default();
        respond(Press::StepAside, &mut table, &visit, &court.realm());
        let aside = scene(&visit, &table, &court.realm());
        assert_eq!(aside.stage, Stage::Bar);
        assert!(aside.cards.is_empty());
        assert_eq!(aside.highlights.marked.len(), 2);
        assert_eq!(aside.highlights.area.len(), 1);
        assert!(aside.title.contains("dourado") && aside.title.contains("verde"));
        respond(Press::Return, &mut table, &visit, &court.realm());
        assert_eq!(scene(&visit, &table, &court.realm()).stage, Stage::Screen);
    }
}
