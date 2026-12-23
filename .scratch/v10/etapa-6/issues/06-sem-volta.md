# 06: Sem volta e a Mão de 7 cartas

**What to build:** com Sem volta, a Mão tem uma carta a mais, e trocar a Mão não existe mais. A tela passa a aceitar 7 cartas ao lado da Reserva.

**Blocked by:** 01 (O Presságio na fila e a primeira Mão que espera)

**Bloqueio externo:** nenhum

**Encaixe:** O Pacto que encarece a troca fica no ticket 12.

**Área de código:** cards, ui, bot, debug

**Status:** done

- [x] O tamanho da Mão ganha 1 carta, somada à do Cálice Dourado, à da Obra e à Lendária, já na primeira Mão
- [x] A ordem de trocar é recusada em qualquer dia, mesmo com ouro e mesmo com troca grátis; nada é cobrado
- [x] O botão de trocar não aparece, e a dica não cita a troca
- [x] O bot não considera a troca com Sem volta, e a run dele não trava
- [x] A tela cabe em 1280×720 com 7 cartas e dois espaços de Reserva, com clique, seleção e revelação funcionando em todas
- [x] Cenários no `Sim`: a primeira Mão tem uma carta a mais; a troca é recusada com ouro sobrando; com Cálice, Obra e uma Fusão completa, a Mão tem 7
- [x] Demo `seven-cards` com 7 cartas e a Reserva cheia, conferida em captura e listada no `CLAUDE.md`
- [x] Sem volta ligado no sorteio e a linha dele no GDD definitivo

## Notas

- `Hand::reroll_price` devolve `None` quando não existe troca; a ordem, o botão e o bot leem essa mesma resposta.
- GDD e glossário fechados no fim da etapa. As frases do `CLAUDE.md` estão em `.scratch/v10/demos/`, e o coordenador as junta no fim da v10.
