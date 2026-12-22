# 05: Plantas e Terrenos nos cantos do Lote

**What to build:** o Tabuleiro mostra de relance onde estão os Terrenos e quem faz parte de uma Planta. No Planejamento, os Terrenos da próxima expansão aparecem apagados fora da borda, e tocar neles mostra o efeito.

**Blocked by:** 01 (Leitura das Plantas), 03 (Terrenos sorteados e o Pasto)

**Bloqueio externo:** etapa 1, 04 (Cantos fixos do Lote)

**Encaixe:** etapa 1: os cantos fixos do Lote, com os lugares do Terreno e da Planta reservados e a demo `board-marks`

**Área de código:** board, ui, debug

**Status:** ready-for-agent

- [ ] Terreno no canto de cima, à direita: árvores no Bosque, pedras de ouro no Veio e ovelhas no Pasto, com arte do Tiny Swords
- [ ] O Terreno aparece com o Lote vazio ou ocupado, no Planejamento e na Batalha
- [ ] Embaixo, à esquerda, uma marca de cor por Planta em que o Lote está, com a mesma cor do contorno e do painel; no Lote mais cheio cabem todas sem cobrir a construção nem a fita
- [ ] A marca acompanha o Tabuleiro na hora: jogar, mover ou expandir a acende ou apaga
- [ ] Na Batalha as marcas das Plantas somem e o Terreno fica
- [ ] Só no Planejamento, os dois Terrenos da próxima expansão aparecem apagados, com borda tracejada, no lugar exato em que vão ficar; no 5×5 não aparece nenhum
- [ ] Passar o mouse ou tocar num Terreno apagado mostra a Ficha com nome, efeito e o aviso de que chega com a próxima expansão; ele não aceita carta nem construção movida
- [ ] Demo `terrains`: os três Terrenos no Tabuleiro, vazios e ocupados, e os da próxima expansão apagados fora da borda
- [ ] A demo `board-marks` da etapa 1 passa a incluir Terreno e Plantas no caso mais cheio
- [ ] Capturas conferidas contra a versão A do protótipo em `.scratch/v10/prototipos/tabuleiro.html`
- [ ] GDD (Informação no Tabuleiro) e a lista de demos do CLAUDE.md atualizados
