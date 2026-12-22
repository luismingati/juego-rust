# 14: A Vidente

**What to build:** a visitante que só vem na primeira Audiência marca Lotes, mostrados antes da resposta. No dia 10, o que estiver neles recebe a promessa.

**Blocked by:** 04 (Níveis de graça numa construção); 05 (A Audiência abre, com o Mercador)

**Bloqueio externo:** nenhum

**Encaixe:** (a marca no canto do Lote é o ticket 17; o calendário atrasado, o 19)

**Área de código:** rounds, board (Lote, Esquadrão e Ficha), ui (destaque dos Lotes)

**Status:** done

- [x] A Vidente só entra no sorteio da primeira Audiência, com 1 chance em 3; nas outras, e quando a lista recomeça, nunca
- [x] Cada Pacto sorteia os Lotes dele ao abrir. A tela os destaca no Tabuleiro antes da resposta, em Lotes ocupados ou vazios
- [x] **Pacto 1**: marca 2 Lotes; no dia 10, a construção em cada um sobe 1 nível de graça, também acima do 3, e abre as escolhas do nível
- [x] **Pacto 2**: marca 1 Lote; no dia 10, a construção nele passa a ter o dobro de tropas, para sempre
- [x] A marca é do Lote, não do conteúdo: fica no lugar quando a construção muda, e o Tabuleiro crescer não a desloca
- [x] Ela age no começo do Planejamento do dia 10, antes de qualquer escolha, e some. Com o Lote vazio, com Melhoria ou com Alojamento no nível 3, perde-se
- [x] O dobro fica na construção, acompanha a mudança de Lote, entra antes do limite de tropas em campo, soma com a Cidadela e não faz nada numa construção sem tropas; a Ficha mostra a origem
- [x] Um aviso conta o que a marca fez ou que ela se perdeu
- [x] O dia da marca vem da posição no calendário, numa função só, para o atraso da etapa 3 poder empurrá-lo
- [x] Cenários no `Sim`: nível de graça que abre a Especialização no dia 10; dobro de tropas mantido depois de mover; marca em Lote vazio perdida
- [x] Teste puro com muitas seeds: a Vidente vem em cerca de 1/3 das primeiras Audiências e nunca depois
- [ ] GDD: as duas ofertas e as regras da Vidente vão para a seção definitiva

## Notas

- Cidadela e Vidente somam: um Esquadrão com as duas tem o triplo de tropas, não o quádruplo.
- O dia que a oferta mostra sai de `seer_day`, que lê o calendário e já considera atraso.
- O GDD e o glossário entram na passada de documentos do fim da etapa.
