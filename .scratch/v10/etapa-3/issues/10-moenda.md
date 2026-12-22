# 10: Moenda

**What to build:** uma Melhoria da Roxa que troca tropas por Torres cada vez mais fortes: no Grito, sacrifica 1 tropa de cada Esquadrão na Cruz, e cada uma dá +2% de dano para sempre às Torres na Cruz.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão)

**Bloqueio externo:** nenhum

**Encaixe:** A Demolição fica no ticket 13 e o Pátio, no 14.

**Área de código:** board, units, cards, ui

**Status:** done

- [x] Rara, 60, Arquétipo de Morte. O sacrifício acontece no Grito, uma vez por Batalha, e leva a última tropa da fila de cada Esquadrão na Cruz
- [x] O Esquadrão com uma só tropa não perde ninguém. Sem Torre na Cruz, não há sacrifício. Duas Moendas que alcançam o mesmo Esquadrão sacrificam uma tropa cada, sem nunca levar a última
- [x] É uma morte aliada normal: conta para Pacto de sangue, Morte explosiva, Mártires e Pensão, e a tropa pode voltar pelo Cemitério
- [x] O dano já vale naquela Batalha. O acumulado fica na carta, como na Arena, e acompanha a Moenda ao trocar de Lote. O acumulado da Melhoria, hoje só de abates da Arena, passa a servir a qualquer Melhoria que cresce, se o Celeiro ainda não tiver feito isso. Entra nos bônus somados, e a Grande obra o amplia. O Torreão do Castelo não recebe
- [x] O Espelho repete o dano na Cruz dele, e os sacrifícios que ele faz também contam para a Moenda copiada, como na Arena
- [x] Só é sorteada com uma Torre, uma construção de tropa e um Lote livre
- [x] A Ficha da Moenda mostra o dano acumulado, e a da Torre mostra a origem. Um efeito curto mostra o sacrifício na Batalha
- [x] Cenários no `Sim`: no Grito cai uma tropa por Esquadrão na Cruz e a Torre fica 2% mais forte por tropa; nunca a última; nada sem Torre; o valor segue na Batalha seguinte e ao mover; a morte alimenta o Pacto de sangue
- [x] GDD: a carta vai para as seções definitivas

## Notas

- O sacrifício acontece logo depois do Grito, na ordem dos Lotes. O dano é mudança de Tabuleiro, então as Torres são refeitas com o bônus na mesma Batalha.
- GDD, glossário e a lista de demos do CLAUDE.md são escritos de uma vez no fechamento da etapa; os itens de documento valem por essa entrega.
