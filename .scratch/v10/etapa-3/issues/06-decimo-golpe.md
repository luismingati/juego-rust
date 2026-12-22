# 06: Décimo golpe

**What to build:** um Decreto da Vermelha que faz o décimo ataque de cada Esquadrão causar 5× de dano, para muitas tropas fracas terem um pico.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão)

**Bloqueio externo:** nenhum

**Área de código:** cards, units, board, ui

**Status:** ready-for-agent

- [ ] Incomum, 35. O décimo ataque do Esquadrão, e cada dez depois dele, causa 5× de dano; com duas cópias, 10×
- [ ] A contagem é do Esquadrão inteiro, pelo Lote, e zera a cada Batalha
- [ ] Cada golpe ou disparo conta um ataque, mesmo com vários alvos: a estocada do lanceiro, o golpe em linha das Lanças do horizonte e as Doutrinas com vários alvos contam um, e a rajada da Chuva eterna conta um. Todos os alvos daquele ataque recebem o dano maior
- [ ] Monges, Torres, castelo, Poderes e reações em cadeia não contam nem recebem
- [ ] O golpe entra na Façanha de maior golpe e no relatório da construção, e dá para notar o golpe na tela pelo número de dano
- [ ] A Ficha do Esquadrão mostra a regra ativa
- [ ] Contagem e fator são funções puras
- [ ] Cenários no `Sim`: dez ataques divididos entre duas tropas do mesmo Esquadrão fazem o décimo causar 5×; dois Esquadrões contam separado; a rajada conta um; a Batalha seguinte começa do zero
- [ ] GDD: a carta vai para a seção de Cartas
