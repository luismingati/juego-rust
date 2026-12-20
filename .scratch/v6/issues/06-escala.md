# 06: Batalha em escala: 500 contra 500

**What to build:** a Batalha roda a cerca de 60 fps em release com 500 unidades de cada lado e continua legível. A barra de vida só aparece em quem está ferido. Números de dano e efeitos de impacto ficam limitados a uns 30 ativos, com prioridade para críticos e golpes grandes. Uma demo `horde` monta 500 contra 500 e mostra o FPS na tela, para conferência manual.

**Blocked by:** 05 (Formação e Grito)

**Status:** ready-for-agent

- [ ] Barra de vida criada só quando a unidade é ferida
- [ ] Limite de ~30 números de dano e efeitos ativos, com prioridade para críticos e golpes grandes (função pura testada)
- [ ] Demo `horde`: 500 contra 500, formação, Grito e luta, com FPS na tela; `CLAUDE.md` atualizado
- [ ] Teste no `Sim`: uma Batalha de 500 contra 500 termina dentro de um tempo de jogo razoável (sem medir tempo real)
- [ ] Ajustes de desempenho (perfilar a demo `horde` em release) até ficar perto de 60 fps; registrar o FPS medido nas notas do ticket
