# 11: Espelho

**What to build:** a Melhoria Espelho repete a Melhoria do Lote imediatamente à esquerda, usando o formato da copiada a partir da própria posição. A posição no Tabuleiro vira um quebra-cabeça: Espelhos em fila repetem a mesma Melhoria, e o Espelho copia até Melhoria Lendária.

**Blocked by:** 10 (Multiplicadores)

**Status:** done

- [x] O Espelho à direita de uma Melhoria dá o efeito dela na Área de influência calculada a partir do Lote do Espelho
- [x] Sem Melhoria à esquerda (borda, Lote vazio ou construção), o Espelho não faz nada, aparece apagado e a Ficha diz por quê
- [x] Espelho copia Espelho: a fila Forja, Espelho, Espelho aplica a Forja três vezes
- [x] O Espelho copia multiplicadores (Arsenal) e Melhorias Lendárias (Legião dos Mártires, Baluarte sagrado, Tambores de guerra, quando existirem)
- [x] O efeito se atualiza quando algo à esquerda é jogado, transformado ou trocado de Lote, e quando o próprio Espelho troca de Lote (uma Melhoria só muda de Lote quando uma construção é movida para cima dela)
- [x] Ao posicionar o Espelho, o Tabuleiro destaca a área que a cópia vai afetar naquele Lote
- [x] O Espelho não conta como Ingrediente de Fusão nem como carta de Arquétipo da Melhoria copiada
- [x] O Espelho é Raro e só é sorteado com uma Melhoria no Tabuleiro
- [x] A Ficha do Espelho mostra o nome da Melhoria copiada, o formato, o efeito e as construções afetadas
- [x] Testes puros da Melhoria efetiva de um Lote: fila de Espelhos, borda, Lote vazio à esquerda
- [x] Cenários no `Sim`: Espelho ao lado da Forja; Espelho sem nada à esquerda; trocar a Forja de Lote muda o efeito
- [x] Demo de captura do Tabuleiro com Espelhos em fila; lista de demos do `CLAUDE.md` atualizada
- [x] GDD atualizado: a regra da cópia e o Espelho no catálogo

## Notas da implementação

- O Espelho é `UpgradeKind::Mirror` (carta `CardId::Mirror`), uma Melhoria como as outras no `Board`: ocupa o Lote como `PlacedUpgrade` e não guarda nada da copiada. A cópia é sempre derivada do Tabuleiro do momento, sem cache.
- A função pura é `effective_upgrade(board, lot)` (`board/influence.rs`): devolve a própria Melhoria ou, no Espelho, a de `mirrored_upgrade(board, lot)`, que olha o Lote `(x-1, y)` e repete a pergunta. `placed_upgrades_affecting` passou a iterar `effective_upgrades`, com a origem no Lote do Espelho; Arsenal, Grande obra, Legião (a `PlacedUpgrade` copiada leva o `legendary`), Troféus, Tesouraria e Cofre-forte funcionam sem código próprio. Baluarte sagrado e Tambores de guerra, quando existirem, precisam só entrar em `with_placed` para o Espelho copiá-los.
- `UpgradeKind::shape()` agora devolve `Option<AreaShape>` (o Espelho não tem formato próprio); `UpgradeKind::area(origem, tamanho)` devolve os Lotes, vazio para o Espelho. `played_upgrade(board, lot, kind)` diz a Melhoria que uma carta valeria se jogada naquele Lote; o destaque da Mão (`hovered_area`) e o bot (`lot_reach`) usam ela.
- Ficha (`board/sheet.rs`): `UpgradeSheet` trocou `legendary` e `shape` por `effective: Option<PlacedUpgrade>` e o método `shape()`. Título do Espelho: "Espelho · Forja · Cruz · +25% de dano"; apagado: "Espelho · sem Melhoria à esquerda para copiar" (`IDLE_MIRROR`) e "sem construções afetadas". Na Ficha da construção a origem da cópia se chama "Espelho" (`origin_name`), mesmo copiando uma Lendária, e o Lote contornado é o do Espelho: "Velocidade +60% Estandarte, Espelho ×2".
- Marcador no Tabuleiro: `marker_look(board, lot)` devolve `MarkerLook { plate, ink, name, copied }`. O Espelho que copia tem placa azulada e o ícone da copiada pequeno no canto; o apagado fica com placa, ícone e nome quase transparentes.
- Sorteio: `mirror_playable` (`cards/mod.rs`) pede, além da regra das Melhorias, uma Melhoria que não seja Espelho no Tabuleiro; senão `Refusal::NothingToMirror` ("Nenhuma Melhoria para copiar"). Como `validate_play` passa por `playable_somewhere`, um Espelho guardado na Reserva fica apagado e não pode ser jogado enquanto não houver o que copiar.
- Fusão e Arquétipo não precisaram de código: `lot_holds` e `holds` comparam o `kind` do Lote, que é `Mirror`. Há testes prendendo os dois.
- Preço: `CardPrices::mirror`, 60, igual ao Arsenal e à Grande obra (primeira estimativa; o ticket 16 calibra). Arte: `Icon_11` (o aro dourado).
- Desvio: jogar uma Melhoria comum à esquerda de um Espelho apagado não destaca a área que o Espelho vai ganhar, só a da carta jogada. O ticket pede o destaque ao posicionar o Espelho.
- Demo: `JUEGO_DEMO=mirror`.
