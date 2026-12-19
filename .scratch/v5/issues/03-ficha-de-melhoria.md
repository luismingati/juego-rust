# 03: Ficha de Melhoria

**What to build:** parado com o mouse por cerca de 0,3 s sobre uma Melhoria posicionada, no Planejamento ou na Batalha, o jogador vê a Ficha:
- a Área de influência fica destacada no Tabuleiro;
- as construções que estão sendo afetadas ficam contornadas;
- um painel mostra nome, formato, efeito e quantas construções a Melhoria afeta (ex.: "Forja · Cruz · +25% de dano · afetando 2 construções").

A Ficha some quando o mouse sai do Lote. Ela não aparece com uma carta da Mão selecionada nem durante o Mover, e o clique continua servindo para Mover.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Função pura que monta a Ficha de uma Melhoria a partir do Tabuleiro e do `Balance`: nome, formato, efeito, Lotes da área e construções afetadas; testes
- [x] Atraso para abrir e fechamento ao sair do Lote
- [x] Destaque da área e contorno das afetadas usando o mesmo mecanismo de destaque de Lotes da Mão
- [x] Funciona no Planejamento e na Batalha; não aparece com carta selecionada nem durante o Mover
- [x] O painel não bloqueia o clique no Tabuleiro

**Notas da implementação:**
- Conteúdo puro em `board/sheet.rs`: `upgrade_sheet` (nome, formato, efeito lido do `Balance`, Lotes da área e construções afetadas) e `LotSheet`, o enum que o ticket 04 estende com a variante de construção (`lines`, `area`, `marked`); `lot_sheet` é a porta de entrada por Lote.
- "Afetadas" segue o que a Batalha aplica (`benefits_from`): construções de tropa recebem tudo; a Torre só Forja, Oficina e Farol; Mercado e Alojamento nada.
- `LotHighlights` ganhou `marked` (contorno dourado, acima da área). A view `ui/sheet_view.rs` escreve área e marcados depois de `ChooseLotHighlights` e antes de pintar.
- Atraso de 0,3 s em tempo real (`hover_step`/`sheet_lot`); a Ficha só abre no Planejamento e na Batalha, sem carta selecionada, sem Mover e sem o ponteiro sobre UI. O painel é `Pickable::IGNORE` e não lê clique, então o Mover segue igual.
- Demo `sheet`: Forja com Arquearia e Quartel afetados e um Mercado na área sem contorno. O ticket 04 pode trocar a demo pela Ficha de construção.

