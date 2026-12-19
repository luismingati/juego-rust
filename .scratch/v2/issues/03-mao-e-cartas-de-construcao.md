# 03: Mão e cartas de construção

Spec: [Reino de cartas](../spec.md)

**What to build:** O Planejamento ganha a Mão.
- Saem 3 cartas sorteadas, com raridade e contador de azar.
- Cada carta tem preço em ouro e aparece grande embaixo da tela.
- O jogador clica numa carta e depois num Lote vazio, que fica destacado, para colocar a construção. Clique direito ou Esc cancela.
- "Trocar Mão" tem preço crescente.
- "Batalhar" descarta o resto da Mão.

O catálogo novo substitui o antigo, com as construções Quartel, Lançaria, Arquearia, Monastério, Torre, Mercado, Casa e Expandir território, e mais as Dádivas. A Torre atira do Lote, o Mercado aumenta a renda, a Casa dá +1 tropa em Cruz e Expandir adiciona uma linha ou coluna, até 5×5.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Testes puros: validação de jogada (ouro, Lote livre, carta válida), sorteio da Mão com seed, preço da troca.
- [ ] Teste de simulação: jogar uma Arquearia num Lote cobra ouro e gera arqueiros na Batalha seguinte.
- [ ] Teste de simulação: Expandir território aumenta o Tabuleiro e o teto é 5×5.
- [ ] Teste de simulação: Casa aumenta o Esquadrão das construções em Cruz; Mercado aumenta a renda.
- [ ] Captura da Mão no Planejamento.
