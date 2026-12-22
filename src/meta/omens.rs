use bevy::prelude::*;

use crate::board::Board;
use crate::cards::effects::PlayerCards;
use crate::cards::powers::random_powers;
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::core::text::percent;
use crate::game::GameSet;
use crate::meta::crests::crest_name;
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::meta::relics::{RelicId, grant_starting_decrees, shape_starting_board};
use crate::rounds::decisions::{PendingDecision, its_turn};
use crate::rounds::restart::RunSetup;

pub struct OmensPlugin;

impl Plugin for OmensPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OmenStart>()
            .init_resource::<OmenChoice>()
            .add_message::<OmenAnswer>()
            .add_message::<OmenSettled>()
            .add_systems(
                RunSetup,
                (
                    call_omens
                        .before(grant_starting_decrees)
                        .before(shape_starting_board),
                    (seal_small_realm, grant_storm_powers)
                        .after(call_omens)
                        .after(shape_starting_board),
                ),
            )
            .add_systems(
                FixedUpdate,
                (
                    its_turn(PendingDecision::Omen).pipe(answer_omen),
                    (seal_small_realm, grant_storm_powers).run_if(on_message::<OmenSettled>),
                )
                    .chain()
                    .in_set(AnswerOmenSet)
                    .in_set(GameSet::Orders),
            );
    }
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AnswerOmenSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Omen {
    GoldRush,
    Tide,
    Firstborn,
    NoReturn,
    Blindfold,
    SecondLife,
    SmallRealm,
    Storm,
}

pub const OMEN_OPTIONS: usize = 3;
const OMEN_RNG_SALT: u64 = 0xD1B5_4A32_D192_ED03;
const STORM_RNG_SALT: u64 = 0xA24B_AED4_963E_E407;
pub const OMENS_IN_PLAY: [Omen; 8] = [
    Omen::GoldRush,
    Omen::Tide,
    Omen::Firstborn,
    Omen::NoReturn,
    Omen::Blindfold,
    Omen::SecondLife,
    Omen::SmallRealm,
    Omen::Storm,
];

impl Omen {
    pub const ALL: [Self; 8] = [
        Self::GoldRush,
        Self::Tide,
        Self::Firstborn,
        Self::NoReturn,
        Self::Blindfold,
        Self::SecondLife,
        Self::SmallRealm,
        Self::Storm,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::GoldRush => "gold_rush",
            Self::Tide => "tide",
            Self::Firstborn => "firstborn",
            Self::NoReturn => "no_return",
            Self::Blindfold => "blindfold",
            Self::SecondLife => "second_life",
            Self::SmallRealm => "small_realm",
            Self::Storm => "storm",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|omen| omen.key() == key)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::GoldRush => "Febre do ouro",
            Self::Tide => "Maré",
            Self::Firstborn => "Primogênitos",
            Self::NoReturn => "Sem volta",
            Self::Blindfold => "Olhos vendados",
            Self::SecondLife => "Segunda vida",
            Self::SmallRealm => "Reino pequeno",
            Self::Storm => "Tempestade",
        }
    }

    pub fn rule(self, balance: &OmenBalance) -> String {
        match self {
            Self::GoldRush => format!(
                "Cada vez que o ouro ganho com abates soma {}% do que a Onda paga sem bônus, suas tropas têm {} de cadência por {}. Os tempos se somam.",
                percent(balance.rush_share),
                signed_percent(balance.rush_cadence),
                secs(balance.rush_secs)
            ),
            Self::Tide => format!(
                "A partir do Grito, a cadência das suas tropas alterna {} por {tide} e {} por {tide}, até o fim da Batalha.",
                signed_percent(balance.high_tide_cadence),
                signed_percent(balance.low_tide_cadence),
                tide = secs(balance.tide_secs)
            ),
            Self::Firstborn => format!(
                "De cada tipo de construção de tropa, a de maior nível gera o Esquadrão ×{}, e as outras geram ÷{}.",
                balance.firstborn_growth, balance.younger_cut
            ),
            Self::NoReturn => format!(
                "+{} carta por Mão, e trocar a Mão não existe mais.",
                balance.no_return_cards
            ),
            Self::Blindfold => format!(
                "A composição da Onda, os Traços e o nome do Chefe ficam escondidos. O prêmio do Espólio vem ×{}.",
                balance.blindfold_reward
            ),
            Self::SecondLife => format!(
                "Suas tropas têm {}% da vida, e cada uma volta {} vez por Batalha.",
                percent(balance.second_life_health),
                balance.second_life_returns
            ),
            Self::SmallRealm => format!(
                "O Tabuleiro fica em 3×3 até o fim da run. Os níveis pagos custam {}% do preço.",
                percent(balance.small_realm_level_price)
            ),
            Self::Storm => format!(
                "Começa com {} Poder aleatório. Cada Poder recupera 1 uso a cada {} de Batalha, até o máximo dele. Suas tropas têm {} de dano.",
                balance.storm_powers,
                secs(balance.storm_recharge_secs),
                signed_percent(balance.storm_troop_damage)
            ),
        }
    }

    pub fn milestone(self) -> Option<OmenMilestone> {
        match self {
            Self::SecondLife => Some(OmenMilestone::FirstVictory),
            Self::SmallRealm => Some(OmenMilestone::LongReign),
            Self::Storm => Some(OmenMilestone::CrestVictory),
            Self::GoldRush | Self::Tide | Self::Firstborn | Self::NoReturn | Self::Blindfold => {
                None
            }
        }
    }

    pub fn unlocked(self, profile: &Profile) -> bool {
        self.milestone()
            .is_none_or(|milestone| milestone.reached(profile))
    }

    pub fn clashes_with(self, relic: RelicId) -> bool {
        matches!(
            (self, relic),
            (Self::NoReturn, RelicId::ScoutMap) | (Self::SmallRealm, RelicId::FertileLands)
        )
    }

    pub fn in_play(self) -> bool {
        OMENS_IN_PLAY.contains(&self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OmenMilestone {
    FirstVictory,
    LongReign,
    CrestVictory,
}

const LONG_REIGN_ROUND: u32 = 20;
const VICTORY_CREST: u32 = 1;

impl OmenMilestone {
    pub fn reached(self, profile: &Profile) -> bool {
        match self {
            Self::FirstVictory => profile.victories > 0,
            Self::LongReign => profile.best_round >= LONG_REIGN_ROUND,
            Self::CrestVictory => profile.best_crest_won >= Some(VICTORY_CREST),
        }
    }

    pub fn condition(self) -> String {
        match self {
            Self::FirstVictory => "Vença uma run".to_string(),
            Self::LongReign => format!("Chegue ao dia {LONG_REIGN_ROUND}"),
            Self::CrestVictory => format!("Vença no {}", crest_name(VICTORY_CREST)),
        }
    }
}

pub fn omen_pool(profile: &Profile, relics: &[RelicId]) -> Vec<Omen> {
    Omen::ALL
        .into_iter()
        .filter(|omen| omen.in_play() && omen.unlocked(profile))
        .filter(|omen| !relics.iter().any(|relic| omen.clashes_with(*relic)))
        .collect()
}

pub fn draw_omens(mut pool: Vec<Omen>, rng: &mut GameRng) -> Vec<Omen> {
    (0..OMEN_OPTIONS.min(pool.len()))
        .map(|_| pool.swap_remove(rng.below(pool.len())))
        .collect()
}

pub fn signed_percent(change: f32) -> String {
    let sign = if change < 0.0 { '−' } else { '+' };
    format!("{sign}{}%", percent(change.abs()))
}

fn secs(secs: f32) -> String {
    format!("{} s", secs.round() as u32)
}

#[derive(Clone, Debug, PartialEq)]
pub struct OmenBalance {
    pub rush_share: f32,
    pub rush_cadence: f32,
    pub rush_secs: f32,
    pub high_tide_cadence: f32,
    pub low_tide_cadence: f32,
    pub tide_secs: f32,
    pub firstborn_growth: u32,
    pub younger_cut: u32,
    pub no_return_cards: usize,
    pub blindfold_reward: u32,
    pub second_life_health: f32,
    pub second_life_returns: u32,
    pub small_realm_level_price: f32,
    pub storm_powers: u32,
    pub storm_recharge_secs: f32,
    pub storm_troop_damage: f32,
}

impl Default for OmenBalance {
    fn default() -> Self {
        Self {
            rush_share: 0.2,
            rush_cadence: 1.0,
            rush_secs: 5.0,
            high_tide_cadence: 0.5,
            low_tide_cadence: -0.25,
            tide_secs: 10.0,
            firstborn_growth: 2,
            younger_cut: 2,
            no_return_cards: 1,
            blindfold_reward: 2,
            second_life_health: 0.5,
            second_life_returns: 1,
            small_realm_level_price: 0.5,
            storm_powers: 1,
            storm_recharge_secs: 30.0,
            storm_troop_damage: -0.2,
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub enum OmenStart {
    #[default]
    Drawn,
    Declined,
    Offered(Vec<Omen>),
    Given(Omen),
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct OmenChoice {
    pub options: Vec<Omen>,
}

impl OmenChoice {
    pub fn pending(&self) -> bool {
        !self.options.is_empty()
    }

    pub fn settle(&mut self, answer: OmenAnswer) -> Option<Option<Omen>> {
        if !self.pending() {
            return None;
        }
        let taken = match answer {
            OmenAnswer::Take(option) => Some(*self.options.get(option)?),
            OmenAnswer::Decline => None,
        };
        self.options.clear();
        Some(taken)
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum OmenAnswer {
    Take(usize),
    Decline,
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OmenSettled;

pub fn omen_settled(choice: Res<OmenChoice>) -> bool {
    !choice.pending()
}

fn call_omens(
    start: Res<OmenStart>,
    profile: Res<Profile>,
    rng: Res<GameRng>,
    mut loadout: ResMut<RunLoadout>,
    mut choice: ResMut<OmenChoice>,
) {
    loadout.omen = None;
    choice.options.clear();
    match &*start {
        OmenStart::Drawn => {
            let pool = omen_pool(&profile, &loadout.relics);
            choice.options = draw_omens(pool, &mut rng.branch(OMEN_RNG_SALT));
        }
        OmenStart::Declined => {}
        OmenStart::Offered(options) => choice.options.clone_from(options),
        OmenStart::Given(omen) => loadout.omen = Some(*omen),
    }
}

fn answer_omen(
    In(its_turn): In<bool>,
    mut answers: MessageReader<OmenAnswer>,
    mut loadout: ResMut<RunLoadout>,
    mut choice: ResMut<OmenChoice>,
    mut settled: MessageWriter<OmenSettled>,
) {
    for answer in answers.read().filter(|_| its_turn) {
        if let Some(taken) = choice.settle(*answer) {
            loadout.omen = taken;
            settled.write(OmenSettled);
        }
    }
}

fn seal_small_realm(loadout: Res<RunLoadout>, mut board: ResMut<Board>) {
    if loadout.has_omen(Omen::SmallRealm) {
        board.close_borders();
    }
}

fn grant_storm_powers(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    rng: Res<GameRng>,
    mut cards: ResMut<PlayerCards>,
) {
    if !loadout.has_omen(Omen::Storm) {
        return;
    }
    let powers = random_powers(balance.omens.storm_powers, &mut rng.branch(STORM_RNG_SALT));
    for power in powers {
        cards
            .collection
            .take_power(power, balance.cards.max_power_slots);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::CardId;
    use crate::cards::hand::{Hand, RerollHand};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::audience::visitors::Pact;
    use crate::rounds::decisions::pending_decision;
    use crate::rounds::restart::RestartRun;
    use crate::rounds::{RunPhase, StartBattle};

    const OFFERED: [Omen; 3] = [Omen::Tide, Omen::NoReturn, Omen::Storm];

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn at_the_choice() -> Sim {
        let mut sim = Sim::new_run_offering(&OFFERED);
        sim.step();
        sim
    }

    #[test]
    fn every_omen_has_its_own_key_name_and_rule() {
        let balance = OmenBalance::default();
        for omen in Omen::ALL {
            assert_eq!(Omen::from_key(omen.key()), Some(omen));
            let same_name = Omen::ALL
                .into_iter()
                .filter(|other| other.name() == omen.name() || other.key() == omen.key());
            assert_eq!(same_name.count(), 1);
            assert!(omen.rule(&balance).ends_with('.'));
        }
        assert_eq!(Omen::from_key("eclipse"), None);
    }

    #[test]
    fn the_rules_read_their_numbers_from_the_balance() {
        let balance = OmenBalance::default();
        assert_eq!(
            Omen::Tide.rule(&balance),
            "A partir do Grito, a cadência das suas tropas alterna +50% por 10 s e −25% por 10 s, até o fim da Batalha."
        );
        assert_eq!(
            Omen::SmallRealm.rule(&balance),
            "O Tabuleiro fica em 3×3 até o fim da run. Os níveis pagos custam 50% do preço."
        );
    }

    fn milestones(victories: u32, best_round: u32, best_crest_won: Option<u32>) -> Profile {
        Profile {
            victories,
            best_round,
            best_crest_won,
            ..Profile::default()
        }
    }

    fn unlocked(profile: &Profile) -> Vec<Omen> {
        Omen::ALL
            .into_iter()
            .filter(|omen| omen.unlocked(profile))
            .collect()
    }

    #[test]
    fn five_omens_come_unlocked_and_three_open_with_the_milestones_of_the_profile() {
        use Omen::{SecondLife, SmallRealm, Storm};
        let first_five = Omen::ALL[..5].to_vec();
        let with = |extra: &[Omen]| [first_five.as_slice(), extra].concat();
        assert_eq!(unlocked(&Profile::default()), first_five);
        assert_eq!(unlocked(&milestones(0, 19, None)), first_five);
        assert_eq!(unlocked(&milestones(1, 15, Some(0))), with(&[SecondLife]));
        assert_eq!(
            unlocked(&milestones(1, 20, Some(0))),
            with(&[SecondLife, SmallRealm])
        );
        assert_eq!(
            unlocked(&milestones(2, 15, Some(1))),
            with(&[SecondLife, Storm])
        );
        assert_eq!(unlocked(&milestones(9, 40, Some(5))), Omen::ALL);
    }

    #[test]
    fn each_locked_omen_says_what_opens_it() {
        let conditions: Vec<String> = Omen::ALL
            .into_iter()
            .filter_map(Omen::milestone)
            .map(OmenMilestone::condition)
            .collect();
        assert_eq!(
            conditions,
            ["Vença uma run", "Chegue ao dia 20", "Vença no Brasão I"]
        );
    }

    #[test]
    fn only_two_relics_clash_with_an_omen() {
        let clashes: Vec<(Omen, RelicId)> = Omen::ALL
            .into_iter()
            .flat_map(|omen| RelicId::ALL.map(|relic| (omen, relic)))
            .filter(|(omen, relic)| omen.clashes_with(*relic))
            .collect();
        assert_eq!(
            clashes,
            [
                (Omen::NoReturn, RelicId::ScoutMap),
                (Omen::SmallRealm, RelicId::FertileLands)
            ]
        );
    }

    #[test]
    fn the_draw_brings_three_different_omens_or_all_there_are() {
        for seed in 0..100 {
            let drawn = draw_omens(Omen::ALL.to_vec(), &mut GameRng::seeded(seed));
            assert_eq!(drawn.len(), OMEN_OPTIONS);
            assert!(drawn[0] != drawn[1] && drawn[1] != drawn[2] && drawn[0] != drawn[2]);
        }
        let two = vec![Omen::Tide, Omen::Storm];
        assert_eq!(draw_omens(two, &mut GameRng::seeded(1)).len(), 2);
        assert!(draw_omens(Vec::new(), &mut GameRng::seeded(1)).is_empty());
    }

    fn offered_over_many_seeds(profile: &Profile, relics: &[RelicId]) -> Vec<Omen> {
        let mut offered = Vec::new();
        for seed in 0..60 {
            let mut sim = Sim::at_council();
            sim.world_mut().insert_resource(OmenStart::Drawn);
            sim.world_mut().insert_resource(GameRng::seeded(seed));
            sim.world_mut().insert_resource(profile.clone());
            sim.world_mut().resource_mut::<RunLoadout>().relics = relics.to_vec();
            sim.begin_run();
            offered.extend(sim.resource::<OmenChoice>().options);
        }
        Omen::ALL
            .into_iter()
            .filter(|omen| offered.contains(omen))
            .collect()
    }

    #[test]
    fn the_run_only_offers_what_the_profile_opened_and_the_relics_allow() {
        let veteran = milestones(9, 40, Some(5));
        for (profile, relics) in [
            (Profile::default(), vec![]),
            (veteran.clone(), vec![]),
            (veteran.clone(), vec![RelicId::ScoutMap]),
            (veteran, vec![RelicId::FertileLands, RelicId::Cornerstone]),
        ] {
            assert_eq!(
                offered_over_many_seeds(&profile, &relics),
                omen_pool(&profile, &relics)
            );
        }
    }

    #[test]
    fn a_small_realm_never_sees_an_expansion() {
        let mut sim = Sim::new_run_offering(&[Omen::SmallRealm]);
        sim.step();
        send(&mut sim, OmenAnswer::Take(0));
        sim.world_mut().resource_mut::<Treasury>().gold = 1_000_000;
        for _ in 0..100 {
            let hand = sim.resource::<Hand>();
            assert!(hand.cards().all(|card| card.id != CardId::Expand));
            send(&mut sim, RerollHand);
        }
        let mut board = sim.world_mut().resource_mut::<Board>();
        assert!(!board.can_expand());
        assert!(!board.expand());
        assert_eq!(board.size(), Board::default().size());
    }

    #[test]
    fn an_answer_that_does_not_exist_leaves_the_choice_open() {
        let mut choice = OmenChoice {
            options: OFFERED.to_vec(),
        };
        assert_eq!(choice.settle(OmenAnswer::Take(3)), None);
        assert!(choice.pending());
        assert_eq!(
            choice.settle(OmenAnswer::Take(1)),
            Some(Some(Omen::NoReturn))
        );
        assert_eq!(choice.settle(OmenAnswer::Decline), None);
    }

    #[test]
    fn the_first_hand_waits_for_the_omen() {
        let mut sim = at_the_choice();
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(pending_decision(sim.world()), Some(PendingDecision::Omen));
        assert!(sim.resource::<Hand>().slots.is_empty());
        send(&mut sim, OmenAnswer::Take(7));
        assert!(sim.resource::<Hand>().slots.is_empty());
        send(&mut sim, OmenAnswer::Take(0));
        assert_eq!(sim.resource::<RunLoadout>().omen, Some(Omen::Tide));
        assert_eq!(sim.resource::<Hand>().cards().count(), 3);
        assert_eq!(pending_decision(sim.world()), None);
    }

    #[test]
    fn the_omen_comes_before_every_other_choice_of_the_first_day() {
        let mut sim = at_the_choice();
        crate::rounds::audience::drill::offer(&mut sim, Pact::RareShipment);
        assert_eq!(pending_decision(sim.world()), Some(PendingDecision::Omen));
        send(&mut sim, OmenAnswer::Take(0));
        assert_eq!(
            pending_decision(sim.world()),
            Some(PendingDecision::Audience)
        );
    }

    #[test]
    fn orders_and_the_battle_wait_for_the_omen() {
        let mut sim = at_the_choice();
        let gold = sim.resource::<Treasury>().gold;
        send(&mut sim, RerollHand);
        send(&mut sim, StartBattle);
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(sim.resource::<Treasury>().gold, gold);
        assert!(sim.resource::<Hand>().slots.is_empty());
        send(&mut sim, OmenAnswer::Decline);
        send(&mut sim, StartBattle);
        assert_eq!(phase(&sim), RunPhase::Battle);
    }

    #[test]
    fn declining_gives_the_same_run_as_never_being_asked() {
        let mut asked = at_the_choice();
        send(&mut asked, OmenAnswer::Decline);
        let mut plain = Sim::new_run();
        plain.step();
        assert_eq!(
            asked.resource::<RunLoadout>(),
            plain.resource::<RunLoadout>()
        );
        assert_eq!(asked.resource::<Hand>(), plain.resource::<Hand>());
        assert_eq!(asked.resource::<Board>(), plain.resource::<Board>());
        assert_eq!(
            asked.world_mut().resource_mut::<GameRng>().next_u64(),
            plain.world_mut().resource_mut::<GameRng>().next_u64()
        );
    }

    #[test]
    fn a_new_run_starts_without_an_omen() {
        let mut sim = at_the_choice();
        send(&mut sim, OmenAnswer::Take(2));
        assert_eq!(sim.resource::<RunLoadout>().omen, Some(Omen::Storm));
        sim.world_mut().insert_resource(OmenStart::Declined);
        send(&mut sim, RestartRun);
        sim.begin_run();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(sim.resource::<RunLoadout>().omen, None);
        assert_eq!(sim.resource::<Hand>().cards().count(), 3);
    }

    #[test]
    fn a_run_can_start_with_a_given_omen() {
        let mut sim = Sim::new_run_with(Omen::Firstborn);
        sim.step();
        assert_eq!(sim.resource::<RunLoadout>().omen, Some(Omen::Firstborn));
        assert_eq!(sim.resource::<Hand>().cards().count(), 3);
    }
}
