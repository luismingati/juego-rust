# 02: A construção mais antiga

**What to build:** prefactor, sem mudança para o jogador. O Tabuleiro hoje não sabe qual construção veio antes. Ele passa a guardar a ordem em que cada uma foi construída, para desempatar construções iguais de mesmo nível. O Embargo Um de cada (ticket 06) usa isso, e os Primogênitos da etapa 6 também.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** board

**Status:** ready-for-agent

- [ ] Cada construção nova recebe a próxima posição na ordem; a inicial é a mais antiga
- [ ] Subir de nível, escolher Aprimoramento, Especialização ou Doutrina e virar Lendária não mudam a ordem
- [ ] Mover e trocar de Lote levam a ordem junto; expandir o Tabuleiro não a altera
- [ ] Uma função pura devolve, para cada tipo de construção, o Lote da que tem o maior nível pago; no empate, o da mais antiga
- [ ] Comparar duas construções ou dois Tabuleiros continua ignorando a ordem, para não quebrar os testes atuais
- [ ] A ordem recomeça na run nova e não aparece em nenhuma tela
- [ ] Testes puros com empate, com troca de Lote depois de construir e com expansão
