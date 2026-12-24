# 02: Cópias dão usos até a 5ª e força depois

**What to build:** repetir um Poder dá mais um uso até a 5ª cópia e, da 6ª em diante, 20% de força por cópia, sem limite. A carta na Mão diz quantas cópias o jogador tem e o que a próxima dá; o painel de Poderes mostra as cópias e a força atual.

**Blocked by:** 01 (Bot guarda a Cura e base de medição)

**Área de código:** cards, ui, bot, documentação

**Status:** done

- [x] O espaço de Poder guarda as cópias, e os usos e a força saem delas por funções puras: 5 cópias dão 5 usos e ×1; 6 dão 5 usos e ×1,2; 10 dão ×2; 20 dão ×4
- [x] A força multiplica o dano da Chuva de flechas, do Incêndio e da Explosão, a cura da Cura divina e o bônus de dano do Grito de guerra. A velocidade do Grito fica em +30%
- [x] Gêmea conta cada cópia em dobro e não passa de 5 usos por conta própria, também quando o Selo chega a um Poder que já estava no espaço
- [x] Relicário, Desertor e Tempestade mexem nos usos depois do limite de 5, com um cenário no `Sim` para cada um. O Relicário não conta como cópia
- [x] Descartar um Poder perde as cópias; os Tambores de guerra continuam iguais
- [x] A carta mostra "Você tem N" e o que a compra dá (+1 uso ou +20% de força), somando o efeito da Gêmea; o texto cabe na carta
- [x] O painel mostra cópias e força sem cobrir a Mão nem a prévia, conferido em captura
- [x] O relatório do bot passa a contar cópias de verdade
- [x] GDD e glossário trazem a regra das cópias

## Notas para quem implementa

- O espaço guarda hoje só os usos por Batalha, já com a Gêmea e o Relicário somados. Separar as três coisas é a primeira parte do trabalho.

## Notas da implementação

- As regras estão em `src/cards/copies.rs`: `copy_uses`, `copy_strength`, `PowerSlot` e os textos (`copies_label`, `purchase_note`). O espaço guarda as cartas compradas e o Selo; `PowerSlot::copies()` já traz o dobro da Gêmea e é o número certo para os marcos.
- `PowerSlot::reinforced(selo)` diz como o espaço fica depois da compra, sem comprar. A carta usa isso, e o ticket 04 pode usar para saber se a compra alcança um marco.
- Usos por Batalha: `CardCollection::uses_per_battle(espaço)`, que soma o Relicário na hora. O Desertor e a Tempestade continuam em `PowerCharges`. O campo `uses_per_round` do catálogo saiu, porque valia 1 em todos os Poderes.
- A força entra em `use_powers`, por `EffectValues::strengthened`, que só mexe em `amount`. O ticket 03 deve trocar a base antes dessa conta. `PowerUsed` ainda não leva a força nem as cópias: o Vendaval vai precisar.
- Os Tambores continuam repondo o Grito de 1 cópia no passo seguinte, então a tropa sob eles não ganha a força das cópias. A regra "vale o maior dos dois" da spec fica para o ticket 05.
- Um Selo Gêmea que não passa (o espaço já tem outro Selo) soma uma cópia só, como a regra dos Selos já dizia.
- O texto da carta quebra em duas linhas: "Você tem 7 · com esta:" e "+20% de força". Quando Selo, compra e Fusão aparecem juntos, o nome e as notas encolhem para o preço caber; sobra pouco espaço para o texto do marco, que deve entrar no lugar da linha de força.
- Os espaços do painel ficaram mais altos (92 px), com a mesma largura, então o enquadramento não mudou. Com o mouse em cima de um Poder com Selo, a regra do Selo ocupa o lugar das cópias.
- Conferido em captura com uma demo temporária, não guardada: 108 cópias com Gêmea no painel, no Planejamento e na Batalha, e a carta com Selo, compra e Fusão juntos, na Mão e na Reserva.
