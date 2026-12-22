# 02: Preço e sorteio de cartas seguem as regras da run

**What to build:** prefactor das cartas. Hoje o preço vem só da tabela, e cada sorteio de Decreto parte da lista inteira. O preço, o conjunto de cartas que podem sair e a recusa de uma jogada passam a receber as regras da run por um caminho só, usado pela Mão, pela Reserva, pela troca de Poder, pela Cópia régia, pela tela e pelo bot. Sem regra nova ligada, nada muda no jogo.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** etapa 1, 01 (Carta com Selo opcional na Mão e na Reserva)

**Área de código:** cards, bot, ui (Mão), rounds (prêmio de Decreto), meta (Selo Real)

**Status:** ready-for-agent

- [ ] Uma única função pura dá o preço de uma carta na run; validação, cobrança, tela e bot usam essa função, e nenhum outro lugar lê a tabela de preços direto
- [ ] Um filtro único diz se uma carta pode sair nesta run; valem-se dele a Mão, a troca de Mão, a Rara garantida, o Decreto de prêmio do Espólio, as 3 opções de Decreto pós-elite e o Decreto do Selo Real
- [ ] Os sorteios de Decreto funcionam com uma lista menor que a de hoje, inclusive com menos de 3 Decretos possíveis e com nenhum, sem quebrar e sem repetir
- [ ] Jogar da Mão, jogar da Reserva, trocar um Poder e usar a Cópia régia passam pela mesma verificação das regras da run e avisam do mesmo jeito que uma carta foi comprada
- [ ] O motivo da recusa aparece na Mão como os de hoje
- [ ] Com as regras padrão, a mesma seed dá as mesmas Mãos, os mesmos preços e a mesma run do bot de antes; um teste compara
- [ ] Testes das funções puras com uma regra de exemplo que muda um preço e tira uma carta
