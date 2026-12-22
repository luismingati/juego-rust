# 17: Marcas da Vidente no Tabuleiro

**What to build:** depois de aceitar, o jogador vê no canto do Lote onde a Vidente marcou e o que vai acontecer ali.

**Blocked by:** 14 (A Vidente)

**Bloqueio externo:** etapa 1, 04 (Cantos fixos do Lote); etapa 1, 16 (Decreto Alicerces e a marca no Lote)

**Encaixe:** etapa 1: os cantos fixos do Lote desenhados no Tabuleiro, com o lugar das marcas (à direita, acima da fita) e a convivência com a marca dos Alicerces; e a Demolição, para o cenário em que a marca fica

**Área de código:** board (view e Ficha), debug

**Status:** ready-for-agent

- [ ] A marca aparece no canto reservado, à direita e acima da fita, em Lote ocupado ou vazio, do aceite até agir
- [ ] O Lote mostra as duas marcas quando também tem a dos Alicerces
- [ ] A Ficha do Lote, mesmo vazio, diz a promessa e os dias que faltam
- [ ] Na Batalha a marca some da tela, como o Selo e as Plantas
- [ ] Demolir o conteúdo do Lote não tira a marca, com um cenário no `Sim`
- [ ] A marca não cobre o nível, a fita de nome nem o ícone do Espelho
- [ ] Demo `seer-marks`, com marca em construção, em Lote vazio e junto dos Alicerces, entra na lista do `CLAUDE.md`
- [ ] GDD: a linha da marca da Vidente vai para a parte definitiva de "Informação no Tabuleiro"
