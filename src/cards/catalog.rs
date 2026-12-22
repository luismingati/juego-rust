use crate::board::ConstructionKind;
use crate::board::influence::UpgradeKind;
use crate::cards::{CardDef, CardId, CardKind, Construct, EffectValues, Rarity};

use crate::cards::archetypes::Archetype;
use crate::cards::fusions::Fusion;
use crate::meta::lineage::Lineage;
use crate::units::Faction;

use Rarity::{Common, Legendary, Rare, Uncommon};

const fn building(
    id: CardId,
    kind: ConstructionKind,
    rarity: Rarity,
    name: &'static str,
    text: &'static str,
) -> CardDef {
    CardDef {
        id,
        kind: CardKind::Construction(Construct::Building(kind)),
        rarity,
        name,
        text,
        values: EffectValues::NONE,
        archetype: None,
        house: None,
        faction: None,
    }
}

const fn power(
    id: CardId,
    rarity: Rarity,
    name: &'static str,
    text: &'static str,
    values: EffectValues,
) -> CardDef {
    CardDef {
        id,
        kind: CardKind::Power,
        rarity,
        name,
        text,
        values,
        archetype: None,
        house: None,
        faction: None,
    }
}

const fn boon(
    id: CardId,
    rarity: Rarity,
    name: &'static str,
    text: &'static str,
    amount: f32,
) -> CardDef {
    CardDef {
        id,
        kind: CardKind::Boon,
        rarity,
        name,
        text,
        values: EffectValues::amount(amount),
        archetype: None,
        house: None,
        faction: None,
    }
}

const fn upgrade(id: CardId, kind: UpgradeKind, rarity: Rarity, text: &'static str) -> CardDef {
    CardDef {
        id,
        kind: CardKind::Upgrade(kind),
        rarity,
        name: kind.name(),
        text,
        values: EffectValues::NONE,
        archetype: None,
        house: None,
        faction: None,
    }
}

const fn decree(id: CardId, rarity: Rarity, name: &'static str, text: &'static str) -> CardDef {
    CardDef {
        id,
        kind: CardKind::Decree,
        rarity,
        name,
        text,
        values: EffectValues::NONE,
        archetype: None,
        house: None,
        faction: None,
    }
}

const fn legendary(id: CardId, fusion: Fusion, name: &'static str, text: &'static str) -> CardDef {
    CardDef {
        id,
        kind: CardKind::Legendary(fusion),
        rarity: Legendary,
        name,
        text,
        values: EffectValues::NONE,
        archetype: None,
        house: None,
        faction: None,
    }
}

pub static CATALOG: [CardDef; CardId::COUNT] = [
    building(
        CardId::Barracks,
        ConstructionKind::Barracks,
        Common,
        "Quartel",
        "Esquadrão de guerreiros",
    ),
    building(
        CardId::Lancery,
        ConstructionKind::Lancery,
        Common,
        "Lançaria",
        "Esquadrão de lanceiros",
    ),
    building(
        CardId::Archery,
        ConstructionKind::Archery,
        Common,
        "Arquearia",
        "Esquadrão de arqueiros",
    ),
    building(
        CardId::Monastery,
        ConstructionKind::Monastery,
        Uncommon,
        "Monastério",
        "Esquadrão de monges que curam",
    )
    .marked(Archetype::Healing),
    building(
        CardId::Tower,
        ConstructionKind::Tower,
        Common,
        "Torre",
        "Atira do Lote na Batalha",
    ),
    building(
        CardId::Market,
        ConstructionKind::Market,
        Rare,
        "Mercado",
        "Mais ouro de renda no Espólio",
    )
    .marked(Archetype::Gold),
    building(
        CardId::House,
        ConstructionKind::House,
        Uncommon,
        "Alojamento",
        "+1 tropa nos Esquadrões vizinhos (Cruz)",
    ),
    CardDef {
        id: CardId::Expand,
        kind: CardKind::Construction(Construct::Expand),
        rarity: Uncommon,
        name: "Expandir território",
        text: "+1 coluna ou linha de Lotes, até 5×5",
        values: EffectValues::NONE,
        archetype: None,
        house: None,
        faction: None,
    },
    power(
        CardId::ArrowRain,
        Common,
        "Chuva de flechas",
        "Dano numa área escolhida",
        EffectValues::power(40.0, 96.0, 0.0, 1),
    ),
    power(
        CardId::WarCry,
        Common,
        "Grito de guerra",
        "Tropas +30% de dano e velocidade por 10 s",
        EffectValues::power(0.3, 0.3, 10.0, 1),
    ),
    power(
        CardId::DivineHeal,
        Uncommon,
        "Cura divina",
        "Cura todas as unidades numa área",
        EffectValues::power(60.0, 128.0, 0.0, 1),
    )
    .marked(Archetype::Healing),
    power(
        CardId::Wildfire,
        Uncommon,
        "Incêndio",
        "Área de fogo com dano contínuo",
        EffectValues::power(15.0, 96.0, 5.0, 1),
    ),
    power(
        CardId::Explosion,
        Rare,
        "Explosão",
        "Dano muito alto numa área pequena",
        EffectValues::power(150.0, 64.0, 0.0, 1),
    ),
    boon(
        CardId::CastleRepair,
        Common,
        "Reparo do castelo",
        "Castelo recupera 30% da vida",
        0.3,
    ),
    boon(
        CardId::GoldChest,
        Common,
        "Baú de ouro",
        "Ganha 35 de ouro",
        35.0,
    ),
    boon(
        CardId::RoyalCopy,
        Rare,
        "Cópia régia",
        "Copia um Decreto ativo à escolha",
        0.0,
    ),
    boon(
        CardId::RoyalDesign,
        Uncommon,
        "Traçado régio",
        "Uma Planta formada sobe 1 nível até o fim da run",
        1.0,
    ),
    boon(
        CardId::Pyre,
        Uncommon,
        "Pira",
        "Demole um Lote e devolve todo o ouro gasto nele",
        0.0,
    )
    .marked(Archetype::Death),
    upgrade(
        CardId::Forge,
        UpgradeKind::Forge,
        Common,
        "+25% de dano na Cruz",
    ),
    upgrade(
        CardId::Banner,
        UpgradeKind::Banner,
        Common,
        "+20% de velocidade na Linha",
    ),
    upgrade(
        CardId::Altar,
        UpgradeKind::Altar,
        Uncommon,
        "Tropas nas Diagonais regeneram vida",
    )
    .marked(Archetype::Healing),
    upgrade(
        CardId::Wall,
        UpgradeKind::Wall,
        Common,
        "+40% de vida na Coluna",
    ),
    upgrade(
        CardId::Graveyard,
        UpgradeKind::Graveyard,
        Rare,
        "Tropas no Anel voltam uma vez por Batalha",
    )
    .marked(Archetype::Death),
    upgrade(
        CardId::Workshop,
        UpgradeKind::Workshop,
        Uncommon,
        "+25% de cadência na Cruz",
    ),
    upgrade(
        CardId::Lighthouse,
        UpgradeKind::Lighthouse,
        Uncommon,
        "+25% de alcance na Coluna",
    ),
    upgrade(
        CardId::Treasury,
        UpgradeKind::Treasury,
        Rare,
        "Abates das tropas no Anel dão +2 de ouro",
    )
    .marked(Archetype::Kill),
    upgrade(
        CardId::Sanctuary,
        UpgradeKind::Sanctuary,
        Uncommon,
        "Tropas na Coluna com Escudo causam +25% de dano",
    )
    .marked(Archetype::Healing),
    upgrade(
        CardId::Trophies,
        UpgradeKind::Trophies,
        Uncommon,
        "Abates das construções na Linha contam em dobro",
    )
    .marked(Archetype::Kill),
    upgrade(
        CardId::Vault,
        UpgradeKind::Vault,
        Uncommon,
        "Ouro guardado conta em dobro em Mercenários e Soldo na Cruz",
    )
    .marked(Archetype::Gold),
    upgrade(
        CardId::Arsenal,
        UpgradeKind::Arsenal,
        Rare,
        "Multiplica por 1,5 o dano das construções na Cruz",
    ),
    upgrade(
        CardId::Mirror,
        UpgradeKind::Mirror,
        Rare,
        "Repete a Melhoria do Lote à esquerda, a partir daqui",
    ),
    upgrade(
        CardId::Arena,
        UpgradeKind::Arena,
        Rare,
        "A cada 10 abates das construções na Cruz, +1% de dano para elas, para sempre",
    )
    .marked(Archetype::Kill),
    decree(
        CardId::BloodPact,
        Uncommon,
        "Pacto de sangue",
        "Cada morte aliada dá +dano a todos até o fim da Batalha",
    )
    .marked(Archetype::Death),
    decree(
        CardId::ExplosiveDeath,
        Rare,
        "Morte explosiva",
        "Aliados explodem ao morrer",
    )
    .marked(Archetype::Death),
    decree(
        CardId::Recruitment,
        Uncommon,
        "Recrutamento",
        "+1 tropa por Esquadrão",
    ),
    decree(
        CardId::WarSpoils,
        Common,
        "Espólio de guerra",
        "Ouro por abate em dobro",
    )
    .marked(Archetype::Kill),
    decree(
        CardId::Fury,
        Common,
        "Fúria",
        "Tropas abaixo de 50% de vida batem mais",
    ),
    decree(
        CardId::Martyrs,
        Uncommon,
        "Mártires",
        "A morte de um monge cura em área",
    )
    .marked(Archetype::Death),
    decree(
        CardId::Vanguard,
        Common,
        "Vanguarda",
        "A primeira tropa de cada Esquadrão tem vida em dobro",
    ),
    decree(CardId::Usury, Uncommon, "Usura", "Teto de Juros maior").marked(Archetype::Gold),
    decree(
        CardId::Aegis,
        Uncommon,
        "Égide",
        "A cura que sobra vira Escudo, até metade da vida",
    )
    .marked(Archetype::Healing),
    decree(
        CardId::Retribution,
        Rare,
        "Retribuição",
        "O Escudo que quebra causa em área o dano que absorveu",
    )
    .marked(Archetype::Healing),
    decree(
        CardId::Bloodthirst,
        Uncommon,
        "Sede de sangue",
        "Cada abate dá +4% de cadência ao Esquadrão que matou até o fim da Batalha",
    )
    .marked(Archetype::Kill),
    decree(
        CardId::MercyBlow,
        Rare,
        "Golpe de misericórdia",
        "O dano que sobra de um abate passa para o inimigo mais próximo",
    )
    .marked(Archetype::Kill),
    decree(
        CardId::Mercenaries,
        Uncommon,
        "Mercenários",
        "+1% de dano das tropas a cada 10 de ouro guardado, até +50%",
    )
    .marked(Archetype::Gold),
    decree(
        CardId::Pay,
        Rare,
        "Soldo",
        "+1 tropa por Esquadrão a cada 50 de ouro guardado, até +3",
    )
    .marked(Archetype::Gold),
    decree(
        CardId::GreatWork,
        Rare,
        "Grande obra",
        "Os bônus em % das Melhorias valem 1,5 vez mais",
    ),
    decree(
        CardId::WarChronicle,
        Rare,
        "Crônica de guerra",
        "+1% de dano das tropas, para sempre, a cada Onda eliminada sem Vazamento",
    ),
    decree(
        CardId::RoyalBank,
        Rare,
        "Banco real",
        "+1 de renda fixa, para sempre, a cada Espólio em que os Juros batem o teto",
    )
    .marked(Archetype::Gold),
    decree(
        CardId::RuinSpoils,
        Rare,
        "Espólio das ruínas",
        "+3% de dano das tropas, para sempre, a cada Demolição do que já lutou",
    )
    .marked(Archetype::Death),
    decree(
        CardId::Foundations,
        Uncommon,
        "Alicerces",
        "Construção num Lote vazio que já teve Demolição entra um nível acima",
    )
    .marked(Archetype::Death),
    decree(
        CardId::Turncoat,
        Rare,
        "Vira-casaca",
        "A cada 10 abates de um Esquadrão, o último inimigo morto volta lutando por você",
    )
    .marked(Archetype::Kill)
    .of_faction(Faction::Red),
    decree(
        CardId::Militia,
        Uncommon,
        "Milícia",
        "Tropas de construções de nível 1 têm vida e dano em dobro",
    )
    .of_faction(Faction::Red),
    decree(
        CardId::TenthBlow,
        Uncommon,
        "Décimo golpe",
        "O décimo ataque de cada Esquadrão causa 5× de dano",
    )
    .of_faction(Faction::Red),
    decree(
        CardId::Pension,
        Common,
        "Pensão",
        "A cada 5 tropas mortas na Batalha, +1 de ouro no Espólio",
    )
    .marked(Archetype::Death)
    .of_faction(Faction::Yellow),
    decree(
        CardId::LivingWall,
        Rare,
        "Muralha viva",
        "Guerreiros e lanceiros somam 10% da vida máxima do castelo à deles",
    )
    .exclusive_to(Lineage::Iron),
    decree(
        CardId::EagleEye,
        Rare,
        "Olho de águia",
        "Flecha de arqueiro bate mais quanto mais longe o alvo, até +50%",
    )
    .exclusive_to(Lineage::Bow),
    decree(
        CardId::Allowance,
        Uncommon,
        "Mesada",
        "A primeira carta jogada em cada dia custa metade",
    )
    .exclusive_to(Lineage::Coin),
    decree(
        CardId::Procession,
        Uncommon,
        "Procissão",
        "No fim da Batalha, cada monge vivo cura 1% da vida do castelo",
    )
    .exclusive_to(Lineage::Faith),
    decree(
        CardId::Clearing,
        Uncommon,
        "Clareira",
        "+8% de vida e dano por Lote vazio na Cruz da construção",
    )
    .of_faction(Faction::Yellow),
    upgrade(
        CardId::Granary,
        UpgradeKind::Granary,
        Rare,
        "A cada 3 Ondas eliminadas, +1 tropa para sempre na construção do Lote de cima",
    )
    .of_faction(Faction::Yellow),
    upgrade(
        CardId::Millstone,
        UpgradeKind::Millstone,
        Rare,
        "No Grito, 1 tropa de cada Esquadrão na Cruz vira +2% de dano para as Torres da Cruz",
    )
    .marked(Archetype::Death)
    .of_faction(Faction::Purple),
    decree(
        CardId::SameBlade,
        Rare,
        "Mesma lâmina",
        "Todas as tropas que atacam usam o dano do Esquadrão mais forte",
    )
    .of_faction(Faction::Purple),
    boon(
        CardId::SecondDawn,
        Rare,
        "Segundo amanhecer",
        "O calendário dos inimigos atrasa um dia",
        0.0,
    )
    .of_faction(Faction::Purple),
    power(
        CardId::Gale,
        Uncommon,
        "Vendaval",
        "Leva todos os inimigos de volta à entrada, menos o Chefe",
        EffectValues::power(0.0, 0.0, 0.0, 1),
    )
    .of_faction(Faction::Purple),
    legendary(
        CardId::MartyrLegion,
        Fusion::MartyrLegion,
        "Legião dos Mártires",
        "Tropas no Anel do Cemitério voltam até 3 vezes por Batalha",
    ),
    legendary(
        CardId::EternalRain,
        Fusion::EternalRain,
        "Chuva eterna",
        "Cada disparo da Arquearia vira uma rajada de 3 flechas",
    ),
    legendary(
        CardId::IronFortress,
        Fusion::IronFortress,
        "Fortaleza de ferro",
        "Os guerreiros do Quartel devolvem parte do dano recebido",
    ),
    legendary(
        CardId::Cathedral,
        Fusion::Cathedral,
        "Catedral",
        "Um pulso periódico cura todas as tropas",
    ),
    legendary(
        CardId::KingsTreasure,
        Fusion::KingsTreasure,
        "Tesouro do Rei",
        "Os Juros ficam sem teto",
    ),
    legendary(
        CardId::HorizonSpears,
        Fusion::HorizonSpears,
        "Lanças do horizonte",
        "O golpe em linha da Lançaria atravessa a Onda inteira",
    ),
    legendary(
        CardId::Bastille,
        Fusion::Bastille,
        "Bastilha",
        "A Torre atira ao mesmo tempo em todos os inimigos ao alcance",
    ),
    legendary(
        CardId::Citadel,
        Fusion::Citadel,
        "Cidadela",
        "As construções na área do Alojamento geram o Esquadrão em dobro",
    ),
    legendary(
        CardId::HolyBulwark,
        Fusion::HolyBulwark,
        "Baluarte sagrado",
        "O Escudo das tropas na Coluna do Santuário não tem limite",
    ),
    legendary(
        CardId::WarDrums,
        Fusion::WarDrums,
        "Tambores de guerra",
        "As tropas na Linha do Estandarte lutam a Batalha inteira sob o Grito de guerra",
    ),
    legendary(
        CardId::Inferno,
        Fusion::Inferno,
        "Inferno",
        "O fogo da Arquearia não apaga; cada flecha a mais aumenta em 10% o dano que o alvo recebe",
    ),
    legendary(
        CardId::StormEye,
        Fusion::StormEye,
        "Olho da tormenta",
        "O Aquecimento da Torre não se perde ao trocar de alvo",
    ),
    legendary(
        CardId::Renegades,
        Fusion::Renegades,
        "Renegados",
        "Todo inimigo morto pelos guerreiros deste Quartel volta lutando do seu lado",
    ),
    legendary(
        CardId::WildsTower,
        Fusion::WildsTower,
        "Torre do ermo",
        "O dano da Torre é multiplicado por 1,15 para cada Lote vazio do Tabuleiro inteiro",
    ),
    legendary(
        CardId::BoneEngine,
        Fusion::BoneEngine,
        "Engenho de ossos",
        "O dano que a Moenda acumula vale também para as tropas na Cruz",
    ),
    legendary(
        CardId::RuinForge,
        Fusion::RuinForge,
        "Forja das ruínas",
        "Cada Demolição da run soma +10% a um multiplicador de dano na Cruz da Forja",
    ),
    legendary(
        CardId::BrothersInArms,
        Fusion::BrothersInArms,
        "Irmandade de armas",
        "As construções desta Fileira lutam no nível da maior delas",
    ),
];
