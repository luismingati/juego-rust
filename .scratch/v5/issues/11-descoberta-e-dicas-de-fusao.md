# 11: Descoberta e dicas de Fusão

**What to build:** as receitas são secretas até serem descobertas. Uma Fusão é descoberta quando a Lendária aparece numa Mão, e a descoberta fica guardada no Perfil.
- Antes da descoberta: quando falta só um Ingrediente para uma Fusão, a carta desse Ingrediente aparece na Mão com um leve brilho roxo, sem texto.
- Depois da descoberta: as cartas de Ingrediente mostram "Combina com <Lendária>", enquanto essa Lendária ainda não tiver sido jogada na run.

**Blocked by:** 08 (Raridade Lendária e a primeira Fusão)

**Status:** done

- [x] O Perfil guarda as Fusões descobertas; ida e volta do arquivo testada; Perfil antigo sem o campo continua sendo lido
- [x] A descoberta é registrada quando a Lendária aparece na Mão; teste no `Sim`
- [x] Função pura que diz, para uma carta da Mão, se ela tem brilho roxo, a dica "Combina com…" ou nada; testes
- [x] Brilho roxo leve, sem texto, na carta do Ingrediente que falta (Fusão não descoberta)
- [x] Texto "Combina com <Lendária>" nas cartas de Ingrediente (Fusão descoberta e ainda não jogada na run)
- [x] Testes e capturas usam Perfil em memória e não tocam o disco

**Notas da implementação:**
- `Profile.discovered_fusions` (chave `discovered_fusions` no arquivo, com `Fusion::key`/`from_key`); Perfil antigo sem a chave lê lista vazia, chaves desconhecidas ou repetidas são ignoradas.
- `discover_dealt_legendaries` (em `cards/fusions.rs`, `Update` quando a `Hand` muda) grava a Fusão no Perfil assim que a Lendária entra na Mão, só mexendo no Perfil quando a descoberta é nova.
- `fusion_hint(card, progress, discovered, record)` devolve `CombinesWith(Lendária)` para qualquer Ingrediente de Fusão descoberta e não jogada na run, `Glow` para o Ingrediente que falta de Fusão não descoberta e `None` no resto.
- View: `card_glows` soma o brilho de raridade e o roxo leve (`hint_glow`, mais fraco que o da Lendária e só com a carta desvirada); `fusion_note` escreve "Combina com <Lendária>" em lilás. Demo `fusion-hint`.
