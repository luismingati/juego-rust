# 01: Revelação da Mão

**What to build:** a Mão passa a entrar com as cartas viradas, que desviram uma a uma. Isso acontece a cada nova Mão (início do Planejamento) e a cada troca de Mão. A carta Rara pulsa num brilho dourado que assenta. Uma carta ainda virada não aceita clique. A animação continua de onde estava quando a Mão é reconstruída por mudança de ouro, Tabuleiro ou seleção, e não recomeça. A revelação de uma Mão de 3 dura por volta de um segundo e meio e usa tempo real, sem ser afetada pela velocidade da Batalha. A pose da Lendária (desvirar por último, com tremor e pausa de suspense) já fica pronta na função pura, embora ainda não exista Lendária no jogo.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Função pura de pose: lado (verso/frente), escala do giro e intensidade do brilho por carta e instante, com começo escalonado por posição; testes em instantes-chave
- [ ] A pose da Lendária desvira por último e tem pausa de suspense; testada na função
- [ ] Função pura que detecta Mão nova (troca, nova rodada) e ignora carta jogada; testes
- [ ] Instante de abertura guardado num recurso; cartas reconstruídas continuam a animação
- [ ] Verso por cima da carta enquanto ela está virada; clique ignorado em carta virada
- [ ] Pulso de brilho da Rara, que depois assenta no brilho normal de raridade
- [ ] Demo `reveal` (Mão no meio da revelação, com uma Rara)
- [ ] As demos `hand`, `upgrades` e `discard` capturam com a revelação terminada
