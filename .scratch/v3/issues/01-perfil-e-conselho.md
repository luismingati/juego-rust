# 01: Perfil salvo e Conselho antes da run

**What to build:** o jogo abre no Conselho, com o botão "Começar" que inicia a run. "Jogar de novo" na tela de fim volta ao Conselho. O Perfil é salvo em disco e conta runs jogadas, vitórias e maior rodada alcançada, mostrados no Conselho. Esta fatia cria o assunto `meta`, a fase `RunPhase::Council`, o `RunLoadout` padrão (que reproduz o jogo atual) e a persistência. Casa, Brasão e Relíquias ainda não existem; o Conselho deixa espaço para eles.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Assunto `src/meta/` com `MetaPlugin` e `MetaViewPlugin` registrados no `game.rs`
- [ ] `Profile` com `parse`/`serialize` puros, testados (ida e volta, linha inválida ignorada, arquivo vazio vira padrão)
- [ ] Caminho do arquivo: `JUEGO_PROFILE`, senão diretório de dados do sistema, senão `perfil.txt`; leitura e gravação só no app real
- [ ] Cenário `NewRun` abre no Conselho; "Começar" roda o `RunSetup` e entra no Planejamento
- [ ] `RestartRun` volta ao Conselho; testes e demos existentes continuam funcionando
- [ ] Fim da run (Vitória ou Derrota) atualiza os contadores do Perfil e grava
- [ ] `JUEGO_DEMO=council` captura o Conselho
- [ ] CLAUDE.md e README atualizados (assunto `meta`, demo nova, `JUEGO_PROFILE`)
