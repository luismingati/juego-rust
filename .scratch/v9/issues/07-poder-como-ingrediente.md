# 07: Poder como Ingrediente

**What to build:** um Poder num espaço de Poder passa a contar como Ingrediente de Fusão. Entrega a Lendária Tambores de guerra (Estandarte + Grito de guerra): as tropas da Linha lutam a Batalha inteira sob o Grito de guerra.

**Blocked by:** 06 (Quatro Fusões novas)

**Status:** done

- [x] O Ingrediente ganha o caso Poder, presente quando o Poder ocupa um espaço de Poder
- [x] Com o Estandarte no Tabuleiro e o Grito de guerra num espaço, a Lendária Tambores de guerra vem na Mão seguinte e transforma o Estandarte
- [x] As tropas das construções na Linha dos Tambores têm o efeito do Grito de guerra do Grito até o fim da Batalha
- [x] O Poder usado como Ingrediente continua no espaço dele e mantém os usos
- [x] A Lendária já oferecida continua valendo se o Poder for descartado depois, como acontece hoje com os outros Ingredientes
- [x] A dica de Fusão aparece na carta de Poder na Mão: brilho roxo antes da descoberta, texto depois
- [x] Cenários no `Sim` para a Fusão; testes puros de Ingrediente presente e faltante com Poder
- [x] GDD atualizado: Tambores de guerra na tabela e Poder na regra de Ingredientes

## Notas da implementação

- `Ingredient` (`cards/fusions.rs`) ganhou o caso `Power(CardId)`, presente quando `CardCollection::power_slot_of` acha o Poder num espaço. `ingredient_present`, `missing_ingredients` e `fusion_progress` recebem agora um terceiro argumento, `powers: &CardCollection`; quem chama é o `Dealer` (`cards/hand.rs`) e o `HandState` (`ui/hand_view.rs`), os dois com `cards.collection`.
- A Fusão é `Fusion::WarDrums` (carta `CardId::WarDrums`, chave do Perfil `war_drums`), no fim de `Fusion`, `RECIPES`, `CardId` e `CATALOG`; `Fusion::COUNT = 10` e `CardId::COUNT = 53`. Preço: `CardPrices::legendary`, como as outras.
- **Efeito**: `UpgradeBoost` ganhou `war_drums`, ligado em `UpgradeBoost::with_placed` no Estandarte transformado (que mantém o +20% de velocidade). O sistema `beat_war_drums` (`board/legendaries.rs`, só com a Batalha solta, `battle_unleashed`) dá `WarCryBuff::lasting` a toda tropa marcada que não tem o efeito ou tem o do Poder, que acaba; a regra pura é `hears_the_drums`. Por isso vale para a tropa que entra ou volta do Cemitério no meio da luta, e usar o Poder não encurta o efeito. Os fatores vêm de `CardId::WarCry.def().values`, os mesmos do Poder, e não somam com ele.
- **Espelho**: copia os Tambores sem código próprio, porque a `PlacedUpgrade` copiada leva o `legendary` e passa por `with_placed`. Testes: `a_mirror_copies_the_war_drums` (`board/influence.rs`) e a linha da Ficha com "Tambores de guerra, Espelho".
- **Oferta já feita**: nada tira a Lendária da Mão quando o Poder é descartado, e a troca de Mão a mantém, como já era com os outros Ingredientes (a spec confirma: "nada desfaz a oferta"). O que muda com o Poder é que um Ingrediente agora pode sumir: sem o Poder, a Lendária recusada não volta nas Mãos seguintes, até o Poder voltar a um espaço. Há um cenário para cada caso.
- **Dica**: não precisou de código na view. `fusion_hint` trabalha por carta e `Ingredient::card()` devolve a carta do Poder; bastou o `fusion_progress` receber os Poderes. A dica continua só na Mão e na Reserva, não na barra de Poderes.
- **Ficha** (`board/sheet.rs`): `SheetAttribute::LastingWarCry` dá a linha "Grito de guerra a Batalha inteira Tambores de guerra" na construção afetada; o título da Melhoria vira "Tambores de guerra · Linha · +20% de velocidade, Grito de guerra a Batalha inteira".
- Demo: `fusion-hint` ganhou um Estandarte no Tabuleiro e o Grito de guerra na Mão, com o brilho roxo. Não há demo própria dos Tambores no Tabuleiro: o `legendary-board` está com os 9 Lotes ocupados, e a placa roxa com o nome é a mesma das outras Melhorias Lendárias.
- **Para o ticket 08 (Doutrina como Ingrediente)**: acrescente `Ingredient::Doctrine(..)` e trate-o em `lot_holds` (a construção do Lote tem a Doutrina), sem argumento novo, porque a Doutrina mora no `Board`. Os `match` exaustivos sobre `Ingredient` que o compilador vai apontar: `Ingredient::name`, `Ingredient::card`, `ingredient_present` (o braço `_` já cai na varredura dos Lotes), `CardKind::card_type` (`cards/mod.rs`) e o ajudante `gather` dos cenários. O ponto que pede decisão é `Ingredient::card()`: a Doutrina não tem carta, e `uses_card` e `fusion_hint` são feitos por carta. Faça `card()` devolver `Option<CardId>` (ou dê à dica uma entrada por Ingrediente) e leve a dica para a tela de escolha de Doutrina. Se a Doutrina for o Ingrediente `transformed`, `transformable_lots` já funciona por `lot_holds`.
