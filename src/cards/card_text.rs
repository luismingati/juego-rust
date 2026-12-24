use crate::cards::CardId;
use crate::cards::powers::gale;
use crate::core::balance::Balance;
use crate::core::text::{compact, fold, percent, signed_percent, times};

const GAP: &str = "{}";

pub fn card_text(card: CardId, balance: &Balance) -> String {
    numbers(card, balance)
        .iter()
        .fold(card.def().text.to_string(), |text, number| {
            text.replacen(GAP, number, 1)
        })
}

pub fn power_text(card: CardId, copies: u32, balance: &Balance) -> String {
    match card {
        CardId::Gale if gale::carries_the_boss(copies) => gale::TEXT_WITH_THE_BOSS.to_string(),
        _ => card_text(card, balance),
    }
}

fn numbers(card: CardId, balance: &Balance) -> Vec<String> {
    let upgrades = &balance.board.upgrades;
    let decrees = &balance.decrees;
    match card {
        CardId::Turncoat => vec![balance.turncoats.kills_per_turn.to_string()],
        CardId::Militia => {
            vec![times(
                1.0 + balance.cards.faction_decrees.militia_bonus_per_copy,
            )]
        }
        CardId::TenthBlow => vec![times(balance.squad_blows.strong_blow_factor)],
        CardId::Pension => vec![
            balance.pension.deaths_per_payment.to_string(),
            balance.pension.gold.to_string(),
        ],
        CardId::Clearing => vec![signed_percent(
            balance.cards.faction_decrees.clearing_bonus_per_lot,
        )],
        CardId::Granary => vec![upgrades.granary_waves_per_troop.to_string()],
        CardId::Millstone => vec![signed_percent(upgrades.millstone_damage_per_troop)],
        CardId::LivingWall => vec![percent(decrees.living_wall_share).to_string()],
        CardId::EagleEye => vec![signed_percent(decrees.eagle_eye_bonus)],
        CardId::Allowance => {
            let share = decrees.allowance_price;
            vec![percent(share.parts as f32 / share.whole as f32).to_string()]
        }
        CardId::Procession => vec![percent(decrees.procession_heal).to_string()],
        CardId::RuinSpoils => vec![signed_percent(balance.growth.ruin_damage_per_demolition)],
        CardId::WildsTower => vec![times(upgrades.wilds_tower_damage)],
        CardId::Inferno => vec![signed_percent(
            balance.constructions.legendaries.inferno_exposure,
        )],
        CardId::RuinForge => vec![signed_percent(upgrades.ruin_forge_step)],
        CardId::ArrowRain | CardId::Explosion => vec![blows(card, balance)],
        CardId::Wildfire => vec![
            compact(card.def().values.duration_secs),
            blows(card, balance),
        ],
        CardId::DivineHeal => vec![percent(balance.cards.powers.divine_heal_share).to_string()],
        _ => Vec::new(),
    }
}

fn blows(card: CardId, balance: &Balance) -> String {
    fold(balance.cards.powers.blows(card).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::catalog;

    #[test]
    fn no_card_shows_an_empty_gap_nor_loses_a_number() {
        let balance = Balance::default();
        for def in catalog() {
            let gaps = def.text.matches(GAP).count();
            assert_eq!(gaps, numbers(def.id, &balance).len(), "{}", def.name);
            assert!(!card_text(def.id, &balance).contains(GAP), "{}", def.name);
        }
    }

    #[test]
    fn the_text_follows_the_balance() {
        let mut balance = Balance::default();
        balance.turncoats.kills_per_turn = 14;
        balance.cards.faction_decrees.militia_bonus_per_copy = 0.5;
        balance.decrees.procession_heal = 0.02;
        assert_eq!(
            card_text(CardId::Turncoat, &balance),
            "A cada 14 abates de um Esquadrão, o último inimigo morto volta lutando por você"
        );
        assert_eq!(
            card_text(CardId::Militia, &balance),
            "Tropas de construções de nível 1 têm vida e dano ×1,5"
        );
        assert_eq!(
            card_text(CardId::Procession, &balance),
            "No fim da Batalha, cada monge vivo cura 2% da vida do castelo"
        );
    }

    #[test]
    fn the_gale_stops_sparing_the_boss_on_its_card_from_the_twentieth_copy() {
        let balance = Balance::default();
        let text = |copies| power_text(CardId::Gale, copies, &balance);
        assert_eq!(text(0), card_text(CardId::Gale, &balance));
        assert!(text(19).ends_with("menos o Chefe"));
        for copies in [20, 21, 300] {
            assert_eq!(
                text(copies),
                "Leva todos os inimigos e o Chefe de volta à entrada"
            );
        }
        assert!(text(20).chars().count() <= text(19).chars().count());
        let rain = power_text(CardId::ArrowRain, 20, &balance);
        assert_eq!(rain, card_text(CardId::ArrowRain, &balance));
    }

    #[test]
    fn the_powers_tell_how_they_follow_the_army() {
        let balance = Balance::default();
        for (card, text) in [
            (CardId::ArrowRain, "3,3× seu golpe mais forte numa área"),
            (
                CardId::Explosion,
                "12,5× seu golpe mais forte numa área pequena",
            ),
            (
                CardId::Wildfire,
                "Fogo por 5 s: 1,25× seu golpe mais forte por segundo",
            ),
            (
                CardId::DivineHeal,
                "Cura 50% da vida máxima das tropas numa área",
            ),
        ] {
            assert_eq!(card_text(card, &balance), text);
        }
    }
}
