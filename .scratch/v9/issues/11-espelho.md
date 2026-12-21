# 11: Espelho

**What to build:** a Melhoria Espelho repete a Melhoria do Lote imediatamente à esquerda, usando o formato da copiada a partir da própria posição. A posição no Tabuleiro vira um quebra-cabeça: Espelhos em fila repetem a mesma Melhoria, e o Espelho copia até Melhoria Lendária.

**Blocked by:** 10 (Multiplicadores)

**Status:** ready-for-agent

- [ ] O Espelho à direita de uma Melhoria dá o efeito dela na Área de influência calculada a partir do Lote do Espelho
- [ ] Sem Melhoria à esquerda (borda, Lote vazio ou construção), o Espelho não faz nada, aparece apagado e a Ficha diz por quê
- [ ] Espelho copia Espelho: a fila Forja, Espelho, Espelho aplica a Forja três vezes
- [ ] O Espelho copia multiplicadores (Arsenal) e Melhorias Lendárias (Legião dos Mártires, Baluarte sagrado, Tambores de guerra, quando existirem)
- [ ] O efeito se atualiza quando algo à esquerda é movido, jogado ou transformado, e quando o próprio Espelho é movido
- [ ] Ao posicionar o Espelho, o Tabuleiro destaca a área que a cópia vai afetar naquele Lote
- [ ] O Espelho não conta como Ingrediente de Fusão nem como carta de Arquétipo da Melhoria copiada
- [ ] O Espelho é Raro e só é sorteado com uma Melhoria no Tabuleiro
- [ ] A Ficha do Espelho mostra o nome da Melhoria copiada, o formato, o efeito e as construções afetadas
- [ ] Testes puros da Melhoria efetiva de um Lote: fila de Espelhos, borda, Lote vazio à esquerda
- [ ] Cenários no `Sim`: Espelho ao lado da Forja; Espelho sem nada à esquerda; mover a Forja muda o efeito
- [ ] Demo de captura do Tabuleiro com Espelhos em fila; lista de demos do `CLAUDE.md` atualizada
- [ ] GDD atualizado: a regra da cópia e o Espelho no catálogo
