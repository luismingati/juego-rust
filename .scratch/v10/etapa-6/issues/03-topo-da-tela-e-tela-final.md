# 03: O Presságio no topo da tela e na tela final

**What to build:** durante a run, o Presságio fica no topo da tela, ao lado do Brasão e dos Traços permanentes, e a regra abre ao passar o mouse. A tela final mostra qual foi jogado.

**Blocked by:** 01 (O Presságio na fila e a primeira Mão que espera)

**Bloqueio externo:** nenhum

**Área de código:** ui, meta, debug

**Status:** ready-for-agent

- [ ] O nome do Presságio aparece no topo no Planejamento, na Batalha e no Espólio, e some quando não há nenhum
- [ ] Passar o mouse abre a regra inteira, sem cobrir a Mão nem o ouro
- [ ] Há espaço ao lado do nome para um aviso curto que muda na Batalha, vazio por enquanto; a Maré e a Febre do ouro o preenchem
- [ ] A tela de Vitória, a de Derrota e a de fim do Reinado mostram o Presságio jogado; sem Presságio, a linha não aparece
- [ ] Funções puras do texto do topo e da linha da tela final têm testes
- [ ] O topo cabe em 1280×720 com Brasão, três Traços permanentes e o Presságio de nome mais longo
- [ ] Demo `omen-hud` com o Presságio no topo e a regra aberta, listada no `CLAUDE.md`. O ticket da Maré acrescenta o aviso da fase a ela
- [ ] GDD: a parte da seção Interface sobre o topo e a tela final
