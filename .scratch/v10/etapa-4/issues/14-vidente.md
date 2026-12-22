# 14: A Vidente

**What to build:** a visitante que só vem na primeira Audiência marca Lotes, mostrados antes da resposta. No dia 10, o que estiver neles recebe a promessa.

**Blocked by:** 04 (Níveis de graça numa construção); 05 (A Audiência abre, com o Mercador)

**Bloqueio externo:** nenhum

**Encaixe:** (a marca no canto do Lote é o ticket 17; o calendário atrasado, o 19)

**Área de código:** rounds, board (Lote, Esquadrão e Ficha), ui (destaque dos Lotes)

**Status:** ready-for-agent

- [ ] A Vidente só entra no sorteio da primeira Audiência, com 1 chance em 3; nas outras, e quando a lista recomeça, nunca
- [ ] Cada Pacto sorteia os Lotes dele ao abrir. A tela os destaca no Tabuleiro antes da resposta, em Lotes ocupados ou vazios
- [ ] **Pacto 1**: marca 2 Lotes; no dia 10, a construção em cada um sobe 1 nível de graça, também acima do 3, e abre as escolhas do nível
- [ ] **Pacto 2**: marca 1 Lote; no dia 10, a construção nele passa a ter o dobro de tropas, para sempre
- [ ] A marca é do Lote, não do conteúdo: fica no lugar quando a construção muda, e o Tabuleiro crescer não a desloca
- [ ] Ela age no começo do Planejamento do dia 10, antes de qualquer escolha, e some. Com o Lote vazio, com Melhoria ou com Alojamento no nível 3, perde-se
- [ ] O dobro fica na construção, acompanha a mudança de Lote, entra antes do limite de tropas em campo, soma com a Cidadela e não faz nada numa construção sem tropas; a Ficha mostra a origem
- [ ] Um aviso conta o que a marca fez ou que ela se perdeu
- [ ] O dia da marca vem da posição no calendário, numa função só, para o atraso da etapa 3 poder empurrá-lo
- [ ] Cenários no `Sim`: nível de graça que abre a Especialização no dia 10; dobro de tropas mantido depois de mover; marca em Lote vazio perdida
- [ ] Teste puro com muitas seeds: a Vidente vem em cerca de 1/3 das primeiras Audiências e nunca depois
- [ ] GDD: as duas ofertas e as regras da Vidente vão para a seção definitiva
