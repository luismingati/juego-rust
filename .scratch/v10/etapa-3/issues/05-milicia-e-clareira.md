# 05: Milícia e Clareira

**What to build:** dois Decretos que premiam o que hoje parece fraqueza: a Milícia (Vermelha) dobra as tropas de construções de nível 1, e a Clareira (Amarela) dá força a quem tem Lotes vazios em volta.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão)

**Bloqueio externo:** nenhum

**Área de código:** cards, board, buildings, ui

**Status:** ready-for-agent

- [ ] Milícia: Incomum, 35. Tropas de construções de nível 1 têm vida e dano em dobro; com duas cópias, ×3. É um multiplicador da construção, na segunda camada, depois dos bônus somados
- [ ] A Milícia vale pelo nível de verdade da construção, some ao chegar ao nível 2 e não afeta a Torre. Só é sorteada com uma construção de tropa no nível 1
- [ ] Clareira: Incomum, 35. +8% de vida e dano por Lote vazio na Cruz da construção, por cópia, na camada dos bônus somados. Vale para as tropas e para o dano da Torre
- [ ] Só conta Lote do Tabuleiro sem nada; a borda não conta. A Grande obra não amplia a Clareira. O bônus muda na hora ao construir, mover ou expandir
- [ ] A Ficha mostra a Milícia e a Clareira com a origem, cada uma na sua camada
- [ ] Os dois Decretos cabem na lista de Decretos e na escolha da Cópia régia com todos ativos (demo `royal-copy`)
- [ ] Funções puras: fator da Milícia por nível e cópias, Lotes vazios na Cruz e bônus da Clareira
- [ ] Cenários no `Sim`: um Quartel de nível 1 com Milícia luta em dobro e perde o bônus no nível 2; tirar o vizinho de um Lote aumenta o bônus da Clareira do outro; a Torre ganha dano e não ganha com a Milícia; a Grande obra não muda a Clareira
- [ ] GDD: as duas cartas e as regras de cópia vão para a seção de Cartas
