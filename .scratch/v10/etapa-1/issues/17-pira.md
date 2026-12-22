# 17: Dádiva Pira

**What to build:** uma Dádiva Incomum nova, de 25 de ouro, que demole um Lote à escolha e devolve todo o ouro gasto nele. A Pira Gêmea demole dois Lotes.

**Blocked by:** 03 (Demolir Melhorias e Lendárias), 11 (Gêmea em Decretos, Poderes, Dádivas e expansão)

**Bloqueio externo:** nenhum

**Área de código:** cards (catálogo, jogada, sorteio), ui (Mão), bot

**Status:** ready-for-agent

- [ ] A Pira é a primeira Dádiva que pede um Lote, e um Lote ocupado: a jogada, os Lotes destacados e o arraste aceitam isso, da Mão e da Reserva
- [ ] Só é sorteada com um Lote que possa ser demolido; Fincada e escolha pendente não contam. Sem alvo, a carta guardada fica apagada com o motivo
- [ ] Passa pelo ponto único de Demolição e devolve 100% do registrado, com o acréscimo de uma Gêmea ou o desconto de outro Selo. Alimenta as cartas que reagem só se o conteúdo já lutou
- [ ] Antes de confirmar, o Lote sob o ponteiro mostra o ouro que volta
- [ ] A Pira só recebe a Gêmea com dois Lotes que possam ser demolidos. O jogador escolhe os dois antes de qualquer Demolição, e cancelar no meio não gasta a carta. Se só restar um Lote possível, ela demole esse
- [ ] O bot nunca joga a Pira, porque ele nunca demole; ela também não vai para a Reserva dele
- [ ] A carta tem Arquétipo de Morte
- [ ] Cenários no `Sim`: devolve tudo e libera o Lote; Melhoria e Lendária; a Gêmea demole dois; escolha pendente recusada; fora do sorteio sem alvo
- [ ] GDD atualizado com a carta na tabela definitiva
