# 01: Remover o RTS

Spec: [Reino de cartas](../spec.md)

**What to build:** O jogo deixa de ter a camada de RTS. Saem:
- peões, coleta, Fontes, madeira e carne, Manutenção e Fome;
- abrigo, reparo e demolição;
- construção livre com Fundação;
- treino em fila e população;
- seleção e ordens de tropas, selo de peões parados e barra de comando de construir/treinar;
- cartas que só faziam sentido no RTS.

O jogo continua abrindo: castelo, ilha, rodadas, ondas atacando o castelo, Poderes, pausa, telas finais e reinício. Tropas do jogador só aparecem pelas teclas de debug, até o ticket 02. A faixa de recursos mostra só o ouro.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Nenhum código, asset carregado ou teste referente a peão, coleta, madeira, carne, manutenção, abrigo, reparo, demolição, fundação, treino ou população.
- [ ] `cargo test` e `cargo clippy --all-targets` limpos; os testes que sobraram passam.
- [ ] O jogo abre e uma onda ataca o castelo (captura com `JUEGO_OFFSCREEN=1`).
