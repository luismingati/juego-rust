# 06: Aviso do teto e Força extra na Ficha

**What to build:** no Planejamento, acima do teto, aparece perto do "Batalhar" quantas tropas o Tabuleiro daria e a Força extra recebida. A Ficha mostra a mesma conta por Esquadrão.

**Blocked by:** 05 (Teto de 250 tropas com Força extra)

**Bloqueio externo:** nenhum

**Área de código:** ui (Planejamento), board (Ficha)

**Status:** ready-for-agent

- [ ] O aviso segue o texto "Tropas 500 de 250 · Força extra +100%" e só aparece acima do teto
- [ ] A conta vem da mesma função que forma os Esquadrões e se atualiza na hora ao jogar carta, subir nível, mover, demolir e mudar o ouro guardado (Soldo)
- [ ] A porcentagem do aviso é a do exército inteiro; a Ficha mostra a do Esquadrão, que pode ser um pouco diferente por causa do arredondamento
- [ ] A Ficha mostra tropas pedidas, tropas que entram e Força extra, e os totais de vida, dano e cura já com ela; abaixo do teto, nada muda
- [ ] O aviso não cobre a Mão com 6 cartas, a Reserva nem a prévia da Onda
- [ ] A demo `troop-cap` mostra o aviso e a Ficha acima do teto, e está na lista do `CLAUDE.md`
- [ ] GDD atualizado na seção de Interface e na da Ficha
