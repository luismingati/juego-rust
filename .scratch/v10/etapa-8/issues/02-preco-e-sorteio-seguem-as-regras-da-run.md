# 02: Preço e sorteio de cartas seguem as regras da run

**What to build:** prefactor das cartas. Hoje o preço vem só da tabela, e cada sorteio de Decreto parte da lista inteira. O preço, o conjunto de cartas que podem sair e a recusa de uma jogada passam a receber as regras da run por um caminho só, usado pela Mão, pela Reserva, pela troca de Poder, pela Cópia régia, pela tela e pelo bot. Sem regra nova ligada, nada muda no jogo.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** etapa 1, 01 (Carta com Selo opcional na Mão e na Reserva)

**Área de código:** cards, bot, ui (Mão), rounds (prêmio de Decreto), meta (Selo Real)

**Status:** done

- [x] Uma única função pura dá o preço de uma carta na run; validação, cobrança, tela e bot usam essa função, e nenhum outro lugar lê a tabela de preços direto
- [x] Um filtro único diz se uma carta pode sair nesta run; valem-se dele a Mão, a troca de Mão, a Rara garantida, o Decreto de prêmio do Espólio, as 3 opções de Decreto pós-elite e o Decreto do Selo Real
- [x] Os sorteios de Decreto funcionam com uma lista menor que a de hoje, inclusive com menos de 3 Decretos possíveis e com nenhum, sem quebrar e sem repetir
- [x] Jogar da Mão, jogar da Reserva, trocar um Poder e usar a Cópia régia passam pela mesma verificação das regras da run e avisam do mesmo jeito que uma carta foi comprada
- [x] O motivo da recusa aparece na Mão como os de hoje
- [x] Com as regras padrão, a mesma seed dá as mesmas Mãos, os mesmos preços e a mesma run do bot de antes; um teste compara
- [x] Testes das funções puras com uma regra de exemplo que muda um preço e tira uma carta

## Notas

- As regras da run moram em `RunRules` (`cards/run_rules.rs`): preço, cartas que podem sair e recusa. O `Kingdom` leva as regras; `Checkout` cobra, conta e avisa a compra nos quatro caminhos de jogar uma carta.
- A função `card_price` ficou só para testes.
- A igualdade com o jogo de antes é conferida pela tabela de preços e pelo conjunto inteiro de cartas e Decretos com as regras padrão; a ordem dos sorteios não mudou.
