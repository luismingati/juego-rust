use crate::cards::CardId;
use crate::cards::decree_choice::DECREE_OPTIONS;
use crate::core::balance::Balance;
use crate::core::text::{percent, signed_percent};
use crate::rounds::audience::offers::{Drawn, PactOffer};
use crate::rounds::run_effects::{multiple, multiple_price};
use crate::rounds::trait_choice::TRAIT_OPTIONS;
use crate::rounds::traits::WaveTrait;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Visitor {
    Witch,
    Merchant,
    Usurer,
    Builder,
    Deserter,
    Abbess,
    Smith,
    Herald,
    Seer,
    Ambassador,
}

impl Visitor {
    pub const ALL: [Self; 10] = [
        Self::Witch,
        Self::Merchant,
        Self::Usurer,
        Self::Builder,
        Self::Deserter,
        Self::Abbess,
        Self::Smith,
        Self::Herald,
        Self::Seer,
        Self::Ambassador,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Witch => "A Bruxa",
            Self::Merchant => "O Mercador",
            Self::Usurer => "O Agiota",
            Self::Builder => "O Mestre de obras",
            Self::Deserter => "O Desertor",
            Self::Abbess => "A Abadessa",
            Self::Smith => "O Ferreiro",
            Self::Herald => "O Arauto",
            Self::Seer => "A Vidente",
            Self::Ambassador => "O Embaixador",
        }
    }

    pub fn short_name(self) -> &'static str {
        let name = self.name();
        name.split_once(' ').map_or(name, |(_, short)| short)
    }

    pub fn greeting(self) -> &'static str {
        match self {
            Self::Witch => "\"Tudo tem um preço, querida Majestade.\"",
            Self::Merchant => "\"Mercadoria rara, só para hoje.\"",
            Self::Usurer => "\"Ouro agora, conversa depois.\"",
            Self::Builder => "\"Para erguer, às vezes é preciso derrubar.\"",
            Self::Deserter => "\"Larguei o inimigo. Posso ser útil.\"",
            Self::Abbess => "\"A fé cura, mas também cobra.\"",
            Self::Smith => "\"Meu martelo está às ordens.\"",
            Self::Herald => "\"Trago um desafio ao seu reino.\"",
            Self::Seer => "\"Eu vi o décimo dia.\"",
            Self::Ambassador => "\"Falo em nome das Facções.\"",
        }
    }

    pub fn avatar(self) -> u32 {
        match self {
            Self::Witch => 20,
            Self::Merchant => 14,
            Self::Usurer => 24,
            Self::Builder => 12,
            Self::Deserter => 7,
            Self::Abbess => 5,
            Self::Smith => 22,
            Self::Herald => 1,
            Self::Seer => 25,
            Self::Ambassador => 3,
        }
    }

    pub fn pacts(self) -> impl Iterator<Item = Pact> {
        Pact::ALL
            .into_iter()
            .filter(move |pact| pact.visitor() == self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Pact {
    WildDecree,
    RareShipment,
    QuickSale,
    Loan,
    InterestDeed,
    LandGrant,
    SwornTroops,
    StolenPower,
    Convalescence,
    ProfaneAegis,
    Challenge,
    LastingOmen,
    MarkedLevels,
    MarkedSquad,
    Peace,
    War,
    HotTemper,
    TwinReflection,
    AnvilSeal,
    RaiseAndRaze,
}

impl Pact {
    pub const ALL: [Self; 20] = [
        Self::WildDecree,
        Self::RareShipment,
        Self::QuickSale,
        Self::Loan,
        Self::InterestDeed,
        Self::LandGrant,
        Self::SwornTroops,
        Self::StolenPower,
        Self::Convalescence,
        Self::ProfaneAegis,
        Self::Challenge,
        Self::LastingOmen,
        Self::MarkedLevels,
        Self::MarkedSquad,
        Self::Peace,
        Self::War,
        Self::HotTemper,
        Self::TwinReflection,
        Self::AnvilSeal,
        Self::RaiseAndRaze,
    ];

    pub fn visitor(self) -> Visitor {
        match self {
            Self::WildDecree | Self::TwinReflection => Visitor::Witch,
            Self::RareShipment | Self::QuickSale => Visitor::Merchant,
            Self::Loan | Self::InterestDeed => Visitor::Usurer,
            Self::LandGrant | Self::RaiseAndRaze => Visitor::Builder,
            Self::SwornTroops | Self::StolenPower => Visitor::Deserter,
            Self::Convalescence | Self::ProfaneAegis => Visitor::Abbess,
            Self::Challenge | Self::LastingOmen => Visitor::Herald,
            Self::MarkedLevels | Self::MarkedSquad => Visitor::Seer,
            Self::Peace | Self::War => Visitor::Ambassador,
            Self::HotTemper | Self::AnvilSeal => Visitor::Smith,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::WildDecree => "bruxa-decreto",
            Self::RareShipment => "mercador-raras",
            Self::QuickSale => "mercador-ouro",
            Self::Loan => "agiota-ouro",
            Self::InterestDeed => "agiota-teto",
            Self::LandGrant => "mestre-expansao",
            Self::SwornTroops => "desertor-tropas",
            Self::StolenPower => "desertor-poder",
            Self::Convalescence => "abadessa-cura",
            Self::ProfaneAegis => "abadessa-egide",
            Self::Challenge => "arauto-desafio",
            Self::LastingOmen => "arauto-traco",
            Self::MarkedLevels => "vidente-niveis",
            Self::MarkedSquad => "vidente-tropas",
            Self::Peace => "embaixador-paz",
            Self::War => "embaixador-guerra",
            Self::HotTemper => "ferreiro-tempera",
            Self::TwinReflection => "bruxa-gemea",
            Self::AnvilSeal => "ferreiro-selo",
            Self::RaiseAndRaze => "mestre-demolicao",
        }
    }

    pub fn full_name(self) -> String {
        format!("{}: {}", self.visitor().short_name(), self.name())
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::WildDecree => "Poção sem rótulo",
            Self::RareShipment => "Carga rara",
            Self::QuickSale => "Venda rápida",
            Self::Loan => "Empréstimo",
            Self::InterestDeed => "Escritura",
            Self::LandGrant => "Terra nova",
            Self::SwornTroops => "Reforço jurado",
            Self::StolenPower => "Poder roubado",
            Self::Convalescence => "Vigília",
            Self::ProfaneAegis => "Égide profana",
            Self::Challenge => "Desafio",
            Self::LastingOmen => "Traço duradouro",
            Self::MarkedLevels => "Dois caminhos",
            Self::MarkedSquad => "Legião prometida",
            Self::Peace => "Paz",
            Self::War => "Guerra",
            Self::HotTemper => "Têmpera quente",
            Self::TwinReflection => "Reflexo",
            Self::AnvilSeal => "Marca na bigorna",
            Self::RaiseAndRaze => "Pedra por pedra",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PactBalance {
    pub first_audience: u32,
    pub audience_interval: u32,
    pub shipment_price: u32,
    pub sale_gold: u32,
    pub sale_days: u32,
    pub loan_gold: u32,
    pub loan_days: u32,
    pub deed_minimum: u32,
    pub sworn_troops: u32,
    pub challenge_traits: usize,
    pub reflection_wound: f32,
    pub seal_price: u32,
    pub master_levels: u8,
    pub seer_chance: usize,
    pub seer_position: u32,
    pub seer_level_lots: usize,
    pub seer_levels: u8,
}

impl Default for PactBalance {
    fn default() -> Self {
        Self {
            first_audience: 3,
            audience_interval: 5,
            shipment_price: 40,
            sale_gold: 80,
            sale_days: 3,
            loan_gold: 100,
            loan_days: 3,
            deed_minimum: 50,
            sworn_troops: 2,
            challenge_traits: 2,
            reflection_wound: 0.2,
            seal_price: 150,
            master_levels: 2,
            seer_chance: 3,
            seer_position: 10,
            seer_level_lots: 2,
            seer_levels: 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PactTerms {
    pub gain: String,
    pub cost: String,
}

impl PactTerms {
    fn new(gain: impl Into<String>, cost: impl Into<String>) -> Self {
        Self {
            gain: gain.into(),
            cost: cost.into(),
        }
    }
}

fn wave_with(traits: &[WaveTrait]) -> String {
    let names: Vec<&str> = traits.iter().map(|wave_trait| wave_trait.name()).collect();
    format!("A Onda de hoje também é {}", names.join(" e "))
}

fn doomed_name(drawn: &Drawn) -> &'static str {
    match drawn {
        Drawn::Doomed { kind, .. } => kind.name(),
        _ => "Uma construção",
    }
}

fn power_name(drawn: &Drawn) -> &'static str {
    match drawn {
        Drawn::Power(card) => card.def().name,
        _ => "Um Poder",
    }
}

pub fn pact_terms(offer: &PactOffer, seer_day: u32, balance: &Balance) -> PactTerms {
    let (pacts, effects) = (&balance.pacts, &balance.effects);
    let traits = offer.traits();
    match offer.pact {
        Pact::WildDecree => PactTerms::new("Um Decreto sorteado, de graça", wave_with(traits)),
        Pact::RareShipment => PactTerms::new(
            format!("A Mão de amanhã traz {} cartas Raras", effects.hand_rares),
            format!("Paga {} de ouro", pacts.shipment_price),
        ),
        Pact::QuickSale => PactTerms::new(
            format!("Recebe {} de ouro", pacts.sale_gold),
            format!(
                "Trocar a Mão custa {} por {} dias, contando hoje",
                multiple_price(effects.reroll_price),
                pacts.sale_days
            ),
        ),
        Pact::Loan => PactTerms::new(
            format!("Recebe {} de ouro", pacts.loan_gold),
            format!("Sem Juros por {} dias, contando hoje", pacts.loan_days),
        ),
        Pact::InterestDeed => PactTerms::new(
            format!("+{} no teto de Juros, para sempre", effects.interest_cap),
            "Entrega todo o ouro",
        ),
        Pact::LandGrant => PactTerms::new(
            format!("{} de graça, agora", CardId::Expand.def().name),
            format!(
                "A próxima Obra custa {}",
                multiple_price(effects.work_price)
            ),
        ),
        Pact::SwornTroops => PactTerms::new(
            format!(
                "+{} tropas num Esquadrão à sua escolha, para sempre",
                pacts.sworn_troops
            ),
            format!("A Onda de hoje vem {}% maior", percent(effects.wave_budget)),
        ),
        Pact::StolenPower => PactTerms::new(
            format!("Poder {}, de graça", power_name(&offer.drawn)),
            "Todos os Poderes têm 1 uso a menos na Batalha de hoje",
        ),
        Pact::Convalescence => PactTerms::new(
            "Cura o castelo inteiro",
            "Os monges não curam na Batalha de hoje",
        ),
        Pact::ProfaneAegis => PactTerms::new("Decreto Égide, de graça", wave_with(traits)),
        Pact::Challenge => PactTerms::new(
            format!(
                "Os abates de hoje pagam ouro {}",
                multiple(effects.kill_gold)
            ),
            wave_with(traits),
        ),
        Pact::LastingOmen => PactTerms::new(
            format!("Um Decreto à sua escolha, entre {DECREE_OPTIONS}"),
            format!("Um Traço permanente à sua escolha, entre {TRAIT_OPTIONS}, já na Onda de hoje"),
        ),
        Pact::MarkedLevels => PactTerms::new(
            format!(
                "No dia {seer_day}, a construção em cada Lote marcado sobe {} nível",
                pacts.seer_levels
            ),
            "Lote vazio ou com Melhoria nesse dia perde a marca",
        ),
        Pact::MarkedSquad => PactTerms::new(
            format!(
                "No dia {seer_day}, a construção no Lote marcado passa a ter o dobro de tropas, para sempre"
            ),
            "Lote vazio ou com Melhoria nesse dia perde a marca",
        ),
        Pact::Peace => PactTerms::new(
            "Uma Facção à sua escolha nunca mais aparece no Espólio",
            "O Espólio passa a ter só duas opções",
        ),
        Pact::War => PactTerms::new(
            "Vencer a Onda de uma Facção à sua escolha sempre traz uma carta do conjunto dela",
            format!(
                "Do próximo Espólio em diante, essa Facção vem com {} Traço a mais",
                balance.rounds.war_traits
            ),
        ),
        Pact::TwinReflection => PactTerms::new(
            "Uma Melhoria sem Selo, à sua escolha, fica Gêmea: o efeito vale duas vezes",
            format!(
                "O castelo perde {}% da vida máxima",
                percent(pacts.reflection_wound)
            ),
        ),
        Pact::AnvilSeal => PactTerms::new(
            "Uma construção sem Selo ganha Dourada, Gêmea ou Fincada, à sua escolha",
            format!("Paga {} de ouro", pacts.seal_price),
        ),
        Pact::RaiseAndRaze => PactTerms::new(
            format!(
                "Uma construção à sua escolha sobe {} níveis",
                pacts.master_levels
            ),
            format!("{} é demolida, sem devolução", doomed_name(&offer.drawn)),
        ),
        Pact::HotTemper => PactTerms::new(
            format!(
                "Tropas com {} de dano, para sempre",
                signed_percent(effects.temper_damage - 1.0)
            ),
            format!(
                "Tropas com {} de vida, para sempre",
                signed_percent(effects.temper_health - 1.0)
            ),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_visitor_has_its_name_and_two_pacts() {
        for visitor in Visitor::ALL {
            let pacts = visitor.pacts().count();
            assert_eq!(pacts, 2, "{visitor:?}");
            assert!(!visitor.short_name().is_empty());
            assert!((1..=25).contains(&visitor.avatar()));
        }
        assert_eq!(Visitor::Builder.short_name(), "Mestre de obras");
    }

    #[test]
    fn the_keys_of_the_pacts_never_repeat() {
        for (index, pact) in Pact::ALL.into_iter().enumerate() {
            assert!(
                Pact::ALL[index + 1..]
                    .iter()
                    .all(|other| other.key() != pact.key()),
                "{}",
                pact.key()
            );
        }
    }
}
