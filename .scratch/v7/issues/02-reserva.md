# 02: Reserva

**What to build:** um espaço fora da Mão que guarda 1 carta para as rodadas seguintes.
- Com uma carta da Mão selecionada, clicar no espaço da Reserva, à esquerda da Mão, guarda a carta. Guardar é grátis. A Mão continua por clique, como hoje; não há arraste.
- Com a Reserva cheia, as duas cartas trocam de lugar: a antiga volta para a Mão.
- A carta da Reserva fica lá até ser jogada ou trocada. Começar a Batalha e trocar a Mão não mexem nela.
- Ela é jogada em qualquer Planejamento como uma carta da Mão, com as mesmas validações e o mesmo preço, pago ao jogar.
- Qualquer carta pode ser guardada, inclusive a Lendária. A Lendária na Reserva não é oferecida de novo.
- Uma carta da Reserva sem jogada válida continua lá, apagada.
- A Reserva começa vazia em toda run.

**Blocked by:** 01 (Bot de balanceamento)

**Status:** ready-for-agent

- [ ] Estado da Reserva (0 ou 1 carta), zerado no início da run e intocado pelo descarte da Mão e pela troca de Mão
- [ ] Guardar e trocar de lugar em função pura testada
- [ ] Jogar a carta da Reserva pelo mesmo caminho de validação e preço da Mão
- [ ] Lendária na Reserva conta como oferecida e não volta à Mão enquanto estiver lá (a oferta hoje só exclui Fusões já no Tabuleiro)
- [ ] Testes no `Sim`: a carta guardada está na Reserva no Planejamento seguinte; trocar a Mão não a muda; guardar com a Reserva cheia troca as duas; jogar da Reserva cobra o preço e esvazia a Reserva; sem ouro, a jogada é recusada e a carta continua lá
- [ ] Teste no `Sim`: a Lendária guardada pode ser jogada rodadas depois e não aparece duplicada na Mão
- [ ] View: espaço da Reserva à esquerda da Mão; clicar nele com uma carta da Mão selecionada guarda; clicar na carta da Reserva a seleciona para jogar; carta apagada quando não há jogada válida
- [ ] Políticas gulosa e poupadora do bot guardam a carta mais cara que não coube no ouro; teste puro
- [ ] Demo `reserve`; `CLAUDE.md` e GDD (Planejamento e Cartas) atualizados
