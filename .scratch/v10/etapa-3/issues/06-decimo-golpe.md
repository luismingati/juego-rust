# 06: Décimo golpe

**What to build:** um Decreto da Vermelha que faz o décimo ataque de cada Esquadrão causar 5× de dano, para muitas tropas fracas terem um pico.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão)

**Bloqueio externo:** nenhum

**Área de código:** cards, units, board, ui

**Status:** done

- [x] Incomum, 35. O décimo ataque do Esquadrão, e cada dez depois dele, causa 5× de dano; com duas cópias, 10×
- [x] A contagem é do Esquadrão inteiro, pelo Lote, e zera a cada Batalha
- [x] Cada golpe ou disparo conta um ataque, mesmo com vários alvos: a estocada do lanceiro, o golpe em linha das Lanças do horizonte e as Doutrinas com vários alvos contam um, e a rajada da Chuva eterna conta um. Todos os alvos daquele ataque recebem o dano maior
- [x] Monges, Torres, castelo, Poderes e reações em cadeia não contam nem recebem
- [x] O golpe entra na Façanha de maior golpe e no relatório da construção, e dá para notar o golpe na tela pelo número de dano
- [x] A Ficha do Esquadrão mostra a regra ativa
- [x] Contagem e fator são funções puras
- [x] Cenários no `Sim`: dez ataques divididos entre duas tropas do mesmo Esquadrão fazem o décimo causar 5×; dois Esquadrões contam separado; a rajada conta um; a Batalha seguinte começa do zero
- [x] GDD: a carta vai para a seção de Cartas

## Notas

- O golpe forte aparece no número de dano, que sai 5× ou 10× maior, sem cor nem tamanho próprios. Os números maiores já têm prioridade quando há muitos na tela.
- Cada `Swing` conta um ataque, antes de virar golpes em alvos: por isso a rajada e o golpe em linha contam um.
- GDD, glossário e a lista de demos do CLAUDE.md são escritos de uma vez no fechamento da etapa; os itens de documento valem por essa entrega.
