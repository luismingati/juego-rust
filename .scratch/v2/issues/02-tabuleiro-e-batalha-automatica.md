# 02: Tabuleiro e Batalha automática

Spec: [Reino de cartas](../spec.md)

**What to build:** Entra a primeira versão jogável do novo ciclo, Planejamento → Batalha → Espólio.
- **Tabuleiro**: começa 3×3 à direita do castelo, com um Quartel nível 1, e aparece no mapa com as sprites das construções.
- **Planejamento**: não tem cronômetro e termina no botão "Batalhar".
- **Batalha**:
  - cada construção de tropa gera seu Esquadrão;
  - as tropas avançam para o leste e lutam sozinhas, com arqueiros e monges atrás;
  - termina quando a Onda morre, ou com Vazamento no castelo se as tropas morrerem.
- **Espólio**: paga renda e abates e volta ao Planejamento.

Teclas de debug colocam construções em Lotes, para testar sem a Mão.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Testes puros: Lote ↔ mundo, `squad_for` (tamanho por nível), Vazamento.
- [ ] Teste de simulação: o Quartel gera o Esquadrão no início da Batalha e as tropas somem no fim.
- [ ] Teste de simulação: as tropas avançam e matam uma onda fraca; a rodada passa para o Espólio e volta ao Planejamento seguinte com ouro.
- [ ] Teste de simulação: sem tropas, a onda causa Vazamento e a rodada termina.
- [ ] Captura mostrando Tabuleiro, Esquadrão e Batalha.
