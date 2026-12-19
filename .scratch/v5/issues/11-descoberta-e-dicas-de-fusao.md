# 11: Descoberta e dicas de Fusão

**What to build:** as receitas são secretas até serem descobertas. Uma Fusão é descoberta quando a Lendária aparece numa Mão, e a descoberta fica guardada no Perfil.
- Antes da descoberta: quando falta só um Ingrediente para uma Fusão, a carta desse Ingrediente aparece na Mão com um leve brilho roxo, sem texto.
- Depois da descoberta: as cartas de Ingrediente mostram "Combina com <Lendária>", enquanto essa Lendária ainda não tiver sido jogada na run.

**Blocked by:** 08 (Raridade Lendária e a primeira Fusão)

**Status:** ready-for-agent

- [ ] O Perfil guarda as Fusões descobertas; ida e volta do arquivo testada; Perfil antigo sem o campo continua sendo lido
- [ ] A descoberta é registrada quando a Lendária aparece na Mão; teste no `Sim`
- [ ] Função pura que diz, para uma carta da Mão, se ela tem brilho roxo, a dica "Combina com…" ou nada; testes
- [ ] Brilho roxo leve, sem texto, na carta do Ingrediente que falta (Fusão não descoberta)
- [ ] Texto "Combina com <Lendária>" nas cartas de Ingrediente (Fusão descoberta e ainda não jogada na run)
- [ ] Testes e capturas usam Perfil em memória e não tocam o disco
