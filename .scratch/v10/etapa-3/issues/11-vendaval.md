# 11: Vendaval

**What to build:** um Poder da Roxa que leva todos os inimigos de volta à entrada, menos o Chefe, para salvar o castelo num aperto.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão)

**Bloqueio externo:** nenhum

**Área de código:** cards, units, ui, bot

**Status:** ready-for-agent

- [ ] Incomum, 40, com 1 uso por Batalha. É usado sem escolher alvo, como o Grito de guerra, e respeita os 4 lugares de Poder e o descarte
- [ ] Leva também Corredores, Sitiantes, Reforços e quem já está batendo no castelo. O Chefe e os convertidos ficam onde estão
- [ ] Os inimigos voltam à entrada espalhados em formação, dentro do campo, sem ficar presos uns nos outros, e recomeçam a andar com o Papel que tinham. Alvos, caminho e golpe em preparo são refeitos
- [ ] Não causa dano, não dá abate e não dispara os efeitos do empurrão da Estocada
- [ ] A Exaustão continua correndo e o Grito não se repete
- [ ] Um efeito de vento curto mostra o uso, e ele continua fluido com 250 inimigos
- [ ] O bot usa o Vendaval como qualquer Poder, sem travar por falta de alvo
- [ ] Cenários no `Sim`: um Corredor no castelo volta à entrada com a mesma vida; o Chefe não sai do lugar; o segundo uso na mesma Batalha não existe; o Poder recarrega na rodada seguinte
- [ ] GDD: a carta vai para a tabela de Poderes
