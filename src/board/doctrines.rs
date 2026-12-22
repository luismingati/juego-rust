use bevy::prelude::*;

use crate::board::archery_doctrines::{ArcheryDoctrineBalance, equip_archery_doctrine};
use crate::board::barracks_doctrines::{BarracksDoctrineBalance, equip_barracks_doctrine};
use crate::board::lancery_doctrines::{LanceryDoctrineBalance, equip_lancery_doctrine};
use crate::board::levels::{Specialization, specialization_options};
use crate::board::monastery_doctrines::{MonasteryDoctrineBalance, equip_monastery_doctrine};
use crate::board::tower_doctrines::{TowerDoctrineBalance, equip_tower_doctrine};
use crate::board::{Board, Construction, ConstructionKind, Lot};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::RunPhase;
use crate::rounds::decisions::{Decisions, PendingDecision};

pub struct DoctrinesPlugin;

impl Plugin for DoctrinesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ChooseDoctrine>()
            .add_message::<ApexReached>()
            .add_systems(
                FixedUpdate,
                choose_doctrines
                    .in_set(GameSet::Orders)
                    .run_if(in_state(RunPhase::Planning)),
            );
    }
}

pub const DOCTRINE_LEVEL: u8 = 5;
pub const APEX_LEVEL: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Doctrine {
    Ember,
    Furnace,
    Ricochet,
    HeavyTip,
    PrizeHunt,
    CleanKill,
    Rampart,
    Riposte,
    Thirst,
    LastBreath,
    Taunt,
    Oath,
    Phalanx,
    Thrust,
    FreshCharge,
    Impact,
    Ambush,
    Trail,
    Purge,
    Vigil,
    Fervor,
    Unction,
    FallenRelic,
    Offering,
    BurningGround,
    Fuse,
    Volley,
    HeatedAim,
    Alarm,
    Lookout,
}

impl Doctrine {
    pub fn name(self) -> &'static str {
        match self {
            Self::Ember => "Brasa",
            Self::Furnace => "Fornalha",
            Self::Ricochet => "Ricochete",
            Self::HeavyTip => "Ponta pesada",
            Self::PrizeHunt => "Cabeça a prêmio",
            Self::CleanKill => "Abate limpo",
            Self::Rampart => "Parede",
            Self::Riposte => "Contragolpe",
            Self::Thirst => "Sede",
            Self::LastBreath => "Último fôlego",
            Self::Taunt => "Provocação",
            Self::Oath => "Juramento",
            Self::Phalanx => "Falange",
            Self::Thrust => "Estocada",
            Self::FreshCharge => "Nova carga",
            Self::Impact => "Impacto",
            Self::Ambush => "Emboscada",
            Self::Trail => "Rastro",
            Self::Purge => "Purificação",
            Self::Vigil => "Vigília",
            Self::Fervor => "Fervor",
            Self::Unction => "Unção",
            Self::FallenRelic => "Relíquia caída",
            Self::Offering => "Entrega",
            Self::BurningGround => "Chão em chamas",
            Self::Fuse => "Estopim",
            Self::Volley => "Saraivada",
            Self::HeatedAim => "Aquecimento",
            Self::Alarm => "Alarme",
            Self::Lookout => "Sentinela",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Self::Ember => "Quem morre em chamas queima 1 inimigo próximo com o fogo da flecha",
            Self::Furnace => "Inimigos em chamas recebem +25% de dano de todas as fontes",
            Self::Ricochet => "Depois do último alvo, a flecha volta para o inimigo mais próximo",
            Self::HeavyTip => "Cada inimigo atravessado soma 20% ao dano da flecha no seguinte",
            Self::PrizeHunt => "O primeiro abate de cada arqueiro na Batalha rende ouro em triplo",
            Self::CleanKill => "O inimigo atingido que fica com menos de 15% de vida morre na hora",
            Self::Rampart => "O guerreiro com outro guerreiro ao lado bloqueia o dobro",
            Self::Riposte => "Cada bloqueio devolve ao atacante o dano bloqueado",
            Self::Thirst => "Os guerreiros recuperam 10% do dano que causam",
            Self::LastBreath => "Ao chegar a zero de vida, o guerreiro luta mais 3 s antes de cair",
            Self::Taunt => "Inimigos a até 2 tiles preferem atacar a Guarda",
            Self::Oath => "Com um guarda vivo, arqueiros e monges recebem 20% menos dano",
            Self::Phalanx => "+15% de dano por lanceiro ao lado, até 2",
            Self::Thrust => "O golpe em linha empurra para trás os inimigos atingidos",
            Self::FreshCharge => "Cada abate recarrega a Investida",
            Self::Impact => "O golpe da carga atordoa por 1,5 s quem for atingido",
            Self::Ambush => "O dano dobrado vale também em Sitiantes",
            Self::Trail => {
                "Cada Corredor abatido dá +5% de dano aos Caçadores até o fim da Batalha"
            }
            Self::Purge => "A cura em área fere os inimigos dentro dela pelo valor curado",
            Self::Vigil => "A tropa curada ganha +10% de cadência por 3 s",
            Self::Fervor => "A Bênção aumenta também a cadência",
            Self::Unction => "A Bênção alcança o dobro da distância",
            Self::FallenRelic => {
                "O monge morto deixa no chão uma relíquia que cura em volta por 5 s"
            }
            Self::Offering => {
                "Abaixo de 25% de vida, o monge morre e cura por inteiro o aliado mais ferido"
            }
            Self::BurningGround => {
                "O chão atingido queima por 3 s: fere e deixa em chamas quem passa"
            }
            Self::Fuse => "O inimigo que morre em chamas explode em área",
            Self::Volley => "A cada 10 disparos, o seguinte atinge 3 alvos",
            Self::HeatedAim => "Cada disparo seguido no mesmo alvo causa +5% de dano",
            Self::Alarm => {
                "Corredores e Sitiantes no alcance recebem +25% de dano de todas as fontes"
            }
            Self::Lookout => "+50% de alcance, e o dano dobrado vale também em Corredores",
        }
    }

    pub fn apex_text(self) -> &'static str {
        match self {
            Self::Ember => "Queima 3 inimigos próximos",
            Self::Furnace => "+50% de dano",
            Self::Ricochet => "Ricocheteia 3 vezes",
            Self::HeavyTip => "40% a cada inimigo",
            Self::PrizeHunt => "Os 3 primeiros abates",
            Self::CleanKill => "Menos de 30% de vida",
            Self::Rampart => "Bloqueia o triplo, até 90%",
            Self::Riposte => "Devolve o dobro",
            Self::Thirst => "Recuperam 25%",
            Self::LastBreath => "Luta mais 6 s",
            Self::Taunt => "A até 4 tiles",
            Self::Oath => "40% menos dano",
            Self::Phalanx => "+30% por lanceiro",
            Self::Thrust => "Empurra o dobro",
            Self::FreshCharge => "O golpe da carga causa dano quíntuplo",
            Self::Impact => "Atordoa por 3 s",
            Self::Ambush => "Dano triplo nos dois",
            Self::Trail => "+10% por Corredor",
            Self::Purge => "Fere pelo dobro",
            Self::Vigil => "+25% de cadência",
            Self::Fervor => "O dobro da cadência",
            Self::Unction => "Alcança todas as tropas",
            Self::FallenRelic => "Cura por 10 s",
            Self::Offering => "Cura os 2 mais feridos",
            Self::BurningGround => "Queima por 6 s",
            Self::Fuse => "Explosão com o dobro do raio",
            Self::Volley => "A cada 5 disparos",
            Self::HeatedAim => "+10% por disparo",
            Self::Alarm => "+50% de dano",
            Self::Lookout => "+100% de alcance",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Milestone<T> {
    pub base: T,
    pub apex: T,
}

impl<T: Copy> Milestone<T> {
    pub const fn new(base: T, apex: T) -> Self {
        Self { base, apex }
    }

    pub fn at(&self, apex: bool) -> T {
        if apex { self.apex } else { self.base }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DoctrineBalance {
    pub archery: ArcheryDoctrineBalance,
    pub barracks: BarracksDoctrineBalance,
    pub lancery: LanceryDoctrineBalance,
    pub monastery: MonasteryDoctrineBalance,
    pub tower: TowerDoctrineBalance,
}

pub fn doctrine_options(specialization: Specialization) -> [Doctrine; 2] {
    match specialization {
        Specialization::FireArrows => [Doctrine::Ember, Doctrine::Furnace],
        Specialization::PiercingArrows => [Doctrine::Ricochet, Doctrine::HeavyTip],
        Specialization::HuntingArrows => [Doctrine::PrizeHunt, Doctrine::CleanKill],
        Specialization::Shieldbearers => [Doctrine::Rampart, Doctrine::Riposte],
        Specialization::Berserkers => [Doctrine::Thirst, Doctrine::LastBreath],
        Specialization::RoyalGuard => [Doctrine::Taunt, Doctrine::Oath],
        Specialization::LongSpears => [Doctrine::Phalanx, Doctrine::Thrust],
        Specialization::Charge => [Doctrine::FreshCharge, Doctrine::Impact],
        Specialization::Hunters => [Doctrine::Ambush, Doctrine::Trail],
        Specialization::AreaHeal => [Doctrine::Purge, Doctrine::Vigil],
        Specialization::Blessing => [Doctrine::Fervor, Doctrine::Unction],
        Specialization::Reliquary => [Doctrine::FallenRelic, Doctrine::Offering],
        Specialization::Incendiary => [Doctrine::BurningGround, Doctrine::Fuse],
        Specialization::RapidFire => [Doctrine::Volley, Doctrine::HeatedAim],
        Specialization::Watchtower => [Doctrine::Alarm, Doctrine::Lookout],
    }
}

pub fn doctrine_home(doctrine: Doctrine) -> Option<(ConstructionKind, Specialization)> {
    ConstructionKind::ALL
        .into_iter()
        .flat_map(|kind| {
            specialization_options(kind)
                .into_iter()
                .flatten()
                .map(move |specialization| (kind, specialization))
        })
        .find(|(_, specialization)| doctrine_options(*specialization).contains(&doctrine))
}

pub fn offered_doctrines(construction: Construction) -> Option<[Doctrine; 2]> {
    construction.specialization.map(doctrine_options)
}

pub fn awaits_doctrine(construction: Construction) -> bool {
    construction.level >= DOCTRINE_LEVEL
        && construction.doctrine.is_none()
        && offered_doctrines(construction).is_some()
}

pub fn pending_doctrine(board: &Board) -> Option<(Lot, Construction, [Doctrine; 2])> {
    board
        .constructions()
        .filter(|(_, construction)| awaits_doctrine(*construction))
        .find_map(|(lot, construction)| Some((lot, construction, offered_doctrines(construction)?)))
}

pub fn adopt(construction: Construction, choice: Doctrine) -> Option<Construction> {
    let offered = offered_doctrines(construction)?;
    (awaits_doctrine(construction) && offered.contains(&choice)).then_some(Construction {
        doctrine: Some(choice),
        ..construction
    })
}

pub fn has_apex(construction: Construction) -> bool {
    construction.doctrine.is_some() && construction.level >= APEX_LEVEL
}

pub fn followers(board: &Board, doctrine: Doctrine) -> impl Iterator<Item = (Lot, bool)> + '_ {
    board
        .constructions()
        .filter(move |(_, construction)| construction.doctrine == Some(doctrine))
        .map(|(lot, construction)| (lot, has_apex(construction)))
}

pub fn equip_doctrine(bearer: &mut EntityCommands, construction: Construction, balance: &Balance) {
    if let Some(doctrine) = construction.doctrine {
        let apex = has_apex(construction);
        equip_archery_doctrine(bearer, doctrine, apex, balance);
        equip_barracks_doctrine(bearer, doctrine, apex, balance);
        equip_lancery_doctrine(bearer, doctrine, apex, balance);
        equip_monastery_doctrine(bearer, doctrine, apex, balance);
        equip_tower_doctrine(bearer, doctrine, apex, balance);
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseDoctrine {
    pub lot: Lot,
    pub doctrine: Doctrine,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApexReached {
    pub lot: Lot,
    pub doctrine: Doctrine,
}

pub fn apex_reached(lot: Lot, before: Construction, after: Construction) -> Option<ApexReached> {
    let doctrine = after.doctrine?;
    (!has_apex(before) && has_apex(after)).then_some(ApexReached { lot, doctrine })
}

fn choose_doctrines(
    decisions: Decisions,
    mut requests: MessageReader<ChooseDoctrine>,
    mut board: ResMut<Board>,
    mut reached: MessageWriter<ApexReached>,
) {
    for &ChooseDoctrine { lot, doctrine } in requests.read() {
        if decisions.next(&board) != Some(PendingDecision::Doctrine) {
            continue;
        }
        let Some(current) = board.construction(lot) else {
            continue;
        };
        if let Some(chosen) = adopt(current, doctrine) {
            board.place(lot, chosen);
            reached.write_batch(apex_reached(lot, current, chosen));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::MAX_CARD_LEVEL;
    use crate::board::doctrine_drill::{LOT, following, undecided};
    use crate::board::levels::{ChooseSpecialization, MoveConstruction, troop_rank};
    use crate::board::raising::{RaiseConstruction, RaiseRefusal, raise_price, raise_refusal};
    use crate::cards::fusions::Fusion;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::StartBattle;
    use crate::rounds::decisions::pending_decision;
    use bevy::ecs::message::Messages;

    fn fire_archery(level: u8) -> Construction {
        Construction {
            level,
            ..Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows)
        }
    }

    fn planning_with(construction: Construction, gold: u32) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut()
            .resource_mut::<Board>()
            .place(LOT, construction);
        sim.world_mut().resource_mut::<Treasury>().gold = gold;
        sim.step();
        sim
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn standing(sim: &Sim) -> Construction {
        sim.resource::<Board>().construction(LOT).unwrap()
    }

    fn choose(sim: &mut Sim, doctrine: Doctrine) {
        send(sim, ChooseDoctrine { lot: LOT, doctrine });
    }

    #[test]
    fn each_doctrine_belongs_to_one_specialization_and_says_what_it_does() {
        let mut seen = Vec::new();
        for kind in ConstructionKind::ALL {
            let specializations = crate::board::levels::specialization_options(kind);
            for option in specializations.into_iter().flatten() {
                for doctrine in doctrine_options(option) {
                    assert!(!seen.contains(&doctrine), "{doctrine:?}");
                    assert!(!doctrine.name().is_empty());
                    assert!(!doctrine.text().is_empty() && !doctrine.apex_text().is_empty());
                    seen.push(doctrine);
                }
            }
        }
        assert!(!seen.is_empty());
    }

    #[test]
    fn only_the_fifth_level_of_a_specialized_building_awaits_a_doctrine() {
        assert!(!awaits_doctrine(fire_archery(4)));
        assert!(awaits_doctrine(fire_archery(5)));
        assert!(awaits_doctrine(fire_archery(9)));
        assert!(!awaits_doctrine(following(Doctrine::Ember, false)));
        for kind in [ConstructionKind::Market, ConstructionKind::House] {
            assert!(!awaits_doctrine(Construction::at_level(kind, 9)));
        }
    }

    #[test]
    fn a_doctrine_of_another_specialization_is_refused() {
        let ripe = fire_archery(5);
        assert_eq!(adopt(ripe, Doctrine::Ricochet), None);
        let ember = adopt(ripe, Doctrine::Ember).unwrap();
        assert_eq!(ember, following(Doctrine::Ember, false));
        assert_eq!(adopt(ember, Doctrine::Furnace), None);
    }

    #[test]
    fn the_apex_needs_the_doctrine_and_the_eighth_level() {
        assert!(!has_apex(fire_archery(8)));
        assert!(!has_apex(following(Doctrine::Ember, false)));
        let apex = following(Doctrine::Ember, true);
        assert!(has_apex(apex));
        let seventh = Construction { level: 7, ..apex };
        let reached = ApexReached {
            lot: LOT,
            doctrine: Doctrine::Ember,
        };
        assert_eq!(apex_reached(LOT, seventh, apex), Some(reached));
        assert_eq!(apex_reached(LOT, apex, apex), None);
    }

    #[test]
    fn paying_the_fifth_level_opens_the_choice_and_holds_the_battle() {
        let balance = Balance::default().constructions;
        let price = raise_price(4, &balance.raising);
        let mut sim = planning_with(fire_archery(4), price);
        send(&mut sim, RaiseConstruction { lot: LOT });
        assert_eq!(sim.resource::<Treasury>().gold, 0);
        assert_eq!(standing(&sim).level, 5);
        assert_eq!(
            pending_decision(sim.world()),
            Some(PendingDecision::Doctrine)
        );
        let growth = troop_rank(5, &balance).damage / troop_rank(4, &balance).damage;
        assert!((growth - 1.25).abs() < 1e-4);
        let phase = |sim: &Sim| *sim.world().resource::<State<RunPhase>>().get();
        send(&mut sim, StartBattle);
        assert_eq!(phase(&sim), RunPhase::Planning);
        choose(&mut sim, Doctrine::Ember);
        assert_eq!(standing(&sim).doctrine, Some(Doctrine::Ember));
        assert_eq!(pending_decision(sim.world()), None);
        send(&mut sim, StartBattle);
        assert_eq!(phase(&sim), RunPhase::Battle);
    }

    #[test]
    fn the_doctrine_waits_its_turn_behind_the_specialization() {
        let mut sim = planning_with(fire_archery(5), 0);
        let tower = Lot::new(0, 0);
        sim.world_mut().resource_mut::<Board>().place(
            tower,
            Construction::at_level(ConstructionKind::Tower, MAX_CARD_LEVEL),
        );
        sim.step();
        assert_eq!(
            pending_decision(sim.world()),
            Some(PendingDecision::Specialization)
        );
        choose(&mut sim, Doctrine::Ember);
        assert_eq!(standing(&sim).doctrine, None);
        send(
            &mut sim,
            ChooseSpecialization {
                lot: tower,
                specialization: Specialization::RapidFire,
            },
        );
        choose(&mut sim, Doctrine::Ember);
        assert_eq!(standing(&sim).doctrine, Some(Doctrine::Ember));
    }

    #[test]
    fn a_building_that_awaits_its_doctrine_does_not_rise() {
        let mut sim = planning_with(fire_archery(5), 10_000);
        assert_eq!(
            raise_refusal(fire_archery(5)),
            Some(RaiseRefusal::AwaitsDoctrine)
        );
        send(&mut sim, RaiseConstruction { lot: LOT });
        assert_eq!(standing(&sim).level, 5);
        assert_eq!(sim.resource::<Treasury>().gold, 10_000);
    }

    #[test]
    fn the_eighth_level_brings_the_apex_without_any_choice() {
        let seventh = Construction {
            level: 7,
            ..following(Doctrine::Furnace, false)
        };
        let mut sim = planning_with(seventh, 10_000);
        let mut cursor = sim
            .world()
            .resource::<Messages<ApexReached>>()
            .get_cursor_current();
        sim.world_mut()
            .write_message(RaiseConstruction { lot: LOT });
        sim.step();
        assert!(has_apex(standing(&sim)));
        assert_eq!(pending_decision(sim.world()), None);
        let messages = sim.world().resource::<Messages<ApexReached>>();
        let reached: Vec<ApexReached> = cursor.read(messages).copied().collect();
        assert_eq!(
            reached,
            vec![ApexReached {
                lot: LOT,
                doctrine: Doctrine::Furnace,
            }]
        );
    }

    #[test]
    fn moving_a_building_keeps_its_doctrine() {
        let ember = following(Doctrine::Ember, false);
        let mut sim = planning_with(ember, 100);
        let to = Lot::new(0, 0);
        send(&mut sim, MoveConstruction { from: LOT, to });
        assert_eq!(sim.resource::<Board>().construction(to), Some(ember));
    }

    #[test]
    fn a_legendary_building_chooses_too_and_stays_legendary() {
        let rain = Construction {
            legendary: Some(Fusion::EternalRain),
            ..fire_archery(5)
        };
        let mut sim = planning_with(rain, 0);
        choose(&mut sim, Doctrine::Furnace);
        assert_eq!(
            standing(&sim),
            Construction {
                doctrine: Some(Doctrine::Furnace),
                ..rain
            }
        );
        let undecided = undecided(standing(&sim));
        assert_eq!(undecided, rain);
    }
}
