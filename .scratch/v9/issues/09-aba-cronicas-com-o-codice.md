# 09: Aba Crônicas com o Códice

**What to build:** o Conselho ganha abas. A primeira é a tela atual, com Casa, Brasão e Relíquias. A segunda, Crônicas, mostra o Códice: um espaço para cada Fusão do jogo, com as descobertas inteiras e as outras como silhuetas.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] O Conselho tem duas abas, e "Começar" fica visível nas duas
- [x] O Códice mostra um espaço por Fusão do catálogo, sem número fixo no código: com as Fusões novas publicadas, mostra 12
- [x] A Fusão descoberta mostra a carta, os Ingredientes e o efeito
- [x] A Fusão não descoberta mostra uma silhueta com "?", sem nome, Ingrediente nem pista
- [x] A aba mostra a contagem de descobertas sobre o total
- [x] As Fusões já descobertas num Perfil antigo aparecem como descobertas
- [x] O Códice lê o catálogo de Fusões e o Perfil, sem estado próprio
- [x] A aba escolhida não é guardada no Perfil: o Conselho abre sempre na primeira
- [x] Demo de captura da aba Crônicas com Fusões descobertas e silhuetas; lista de demos do `CLAUDE.md` atualizada
- [x] GDD e glossário atualizados: Códice e Crônicas saem da seção "Planejado"

## Notas da implementação

- **Abas** (`meta/council.rs`): o recurso `CouncilTab { Realm, Chronicles }` diz a aba aberta, e a mensagem `ChooseCouncilTab` a troca. `open_first_tab` repõe a primeira em `OnEnter(RunPhase::Council)`, então o Conselho abre sempre nela e nada vai para o Perfil. A primeira aba se chama "Reino": "preparação" está na lista de termos a evitar do Conselho.
- **Tela** (`meta/council_view.rs`): abaixo do título ficam os dois botões de aba (`TabButton`), depois uma página por aba (`CouncilPage`, as duas com a mesma altura, `PAGE_HEIGHT`) e os botões. Só a página da aba aberta fica visível (`show_chosen_tab`), por isso "Começar" e "Sair" não saem do lugar. O subtítulo e a faixa do Perfil ficaram dentro da página Reino.
- **Códice** (`meta/codex.rs`): `codex_entries(&Profile)` devolve uma entrada por `Fusion::ALL`, `Discovered(CodexPage)` ou `Hidden`, e `codex_count` devolve "descobertas/total". Não há recurso nem número fixo: depois do merge do ticket 06 a mesma tela passou de 5 para 9 espaços sem mudar nada aqui, e chega a 12 quando o 07 e o 08 entrarem. O nome do Ingrediente vem de `Ingredient::name()`.
- **View do Códice** (`meta/codex_view.rs`): fita "Códice · 3/9" (o total acompanha o catálogo) e uma grade de 4 colunas, preenchida uma vez ao entrar no Conselho. O espaço descoberto mostra a arte da carta, o nome, os Ingredientes e o efeito; o não descoberto, um papel escuro com um "?" e nada que dependa da Fusão.
- **Tamanho conferido com 12**: a grade foi capturada com 12 espaços de mentira (3 linhas), usando o Ingrediente e o efeito mais compridos da tabela do GDD no mesmo espaço; coube, sem sobra. Um texto maior que esses vaza do espaço. Mais de 12 Fusões pedem uma 4ª linha, que só cabe sem a faixa das Façanhas.
- **Lugar das Façanhas (ticket 14)**: a página Crônicas cria um corpo vazio para cada `ChroniclesSection::ALL`, de cima para baixo. Para acrescentar: nova variante `Feats` no enum e no `ALL` (`council_view.rs`), e uma view em `meta/` que acha o corpo com `chronicles_body(&sections, ChroniclesSection::Feats)` num sistema de `OnEnter(RunPhase::Council)` em `CouncilViewSet::Sections`, como o `fill_codex`, registrada no `MetaViewPlugin`. Com 12 Fusões sobram cerca de 60 px de altura abaixo do Códice: cabe uma faixa de uma linha, como a de "Runs jogadas · Vitórias · Recorde" da aba Reino (`hint_plate`), não um painel alto.
- **Testes**: as funções puras do Códice e o Perfil antigo em `codex.rs`; as abas no `Sim` em `council.rs` (abre na primeira, troca, "Começar" funciona na Crônicas, volta à primeira depois de "Jogar de novo", não toca o Perfil).
- Demo nova: `chronicles`. Fica no `debug.rs`, como a `council`, porque precisa de um Perfil de exemplo e de não pular o Conselho.
