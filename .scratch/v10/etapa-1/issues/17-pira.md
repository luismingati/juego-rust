# 17: Dádiva Pira

**What to build:** uma Dádiva Incomum nova, de 25 de ouro, que demole um Lote à escolha e devolve todo o ouro gasto nele. A Pira Gêmea demole dois Lotes.

**Blocked by:** 03 (Demolir Melhorias e Lendárias), 11 (Gêmea em Decretos, Poderes, Dádivas e expansão)

**Bloqueio externo:** nenhum

**Área de código:** cards (catálogo, jogada, sorteio), ui (Mão), bot

**Status:** done

- [x] A Pira é a primeira Dádiva que pede um Lote, e um Lote ocupado: a jogada, os Lotes destacados e o arraste aceitam isso, da Mão e da Reserva
- [x] Só é sorteada com um Lote que possa ser demolido; Fincada e escolha pendente não contam. Sem alvo, a carta guardada fica apagada com o motivo
- [x] Passa pelo ponto único de Demolição e devolve 100% do registrado, com o acréscimo de uma Gêmea ou o desconto de outro Selo. Alimenta as cartas que reagem só se o conteúdo já lutou
- [x] Antes de confirmar, o Lote sob o ponteiro mostra o ouro que volta
- [x] A Pira só recebe a Gêmea com dois Lotes que possam ser demolidos. O jogador escolhe os dois antes de qualquer Demolição, e cancelar no meio não gasta a carta. Se só restar um Lote possível, ela demole esse
- [x] O bot nunca joga a Pira, porque ele nunca demole; ela também não vai para a Reserva dele
- [x] A carta tem Arquétipo de Morte
- [x] Cenários no `Sim`: devolve tudo e libera o Lote; Melhoria e Lendária; a Gêmea demole dois; escolha pendente recusada; fora do sorteio sem alvo
- [x] GDD atualizado com a carta na tabela definitiva

## Notas

- O jogo não tem arraste de carta: a Pira é selecionada e o Lote, clicado.
- O ouro que volta aparece escrito sobre o Lote; a Pira Gêmea deixa o primeiro Lote marcado até o segundo clique.
- O GDD, o GLOSSARY e a frase da demo no CLAUDE.md entram no lote de documentação do fim da etapa.
