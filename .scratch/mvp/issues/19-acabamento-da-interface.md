# 19: Acabamento da interface

Spec: [MVP jogável](../spec.md)

**What to build:** Toda a interface ganha o visual do protótipo `prototype/interface`, com os elementos do pacote em 9-slice (papel, madeira, fitas, botões grandes, espadas): faixa de recursos, medalhão, espada do castelo, prévia da onda, barra de comando com retrato e vida da seleção, botões com custo e bloqueio "Desbloqueio", Poderes, resumo, cartas, pausa, vitória e derrota. Entra também o selo "N peões parados", visível só quando há peões parados, que com clique ou tecla `.` seleciona o próximo peão parado e leva a câmera até ele.

**Blocked by:** 10, 13, 16, 17, 18

**Status:** done

- [x] Teste de simulação: a contagem de peões parados está correta e `.` seleciona o próximo e move a câmera.
- [x] Capturas de tela de Preparação, Cerco, resumo, cartas, pausa, vitória e derrota conferem com o protótipo. (vitória e derrota: ver observação)
- [x] Nenhuma tela usa texto ou caixa sem os elementos do pacote. (vitória e derrota: ver observação)

**Observação:** as telas de vitória e derrota (e o reinício) ficaram de fora deste ticket porque o ticket 18 as substitui em paralelo num arquivo novo; o `EndOverlay` antigo continua em `round_view.rs` sem mudanças. Depois do merge do 18, basta aplicar o `ui_kit` (faixa grande azul/vermelha em `Skin::Ribbon`, painel `Skin::Banner`, botões `kit_button`) a essas telas. Os pedaços 9-slice montados a partir de `UI Elements` ficam em `assets/ui/`. Para capturas com a tela bloqueada no macOS, use `JUEGO_OFFSCREEN=1` junto com `JUEGO_SCREENSHOT` (renderiza numa imagem em vez da janela); `JUEGO_DEMO=pause` abre a pausa.
