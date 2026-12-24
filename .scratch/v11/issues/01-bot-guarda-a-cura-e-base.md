# 01: Bot guarda a Cura e base de medição

**What to build:** o bot deixa de gastar a Cura divina no Grito, quando ninguém está ferido, e passa a usá-la quando metade das tropas estiver ferida. O relatório mostra as cópias de cada Poder no fim da run. Com isso, fica guardada a base de medição do jogo antes de qualquer mudança nos Poderes.

**Blocked by:** None (can start immediately)

**Área de código:** bot, documentação

**Status:** ready-for-agent

- [ ] A Cura divina só sai quando pelo menos metade das tropas vivas está ferida, mirando onde os feridos estão; os outros Poderes continuam saindo no Grito
- [ ] A regra de quando curar é uma função pura com testes; um cenário no `Sim` mostra que a Cura não sai no Grito e sai depois
- [ ] O relatório mostra as cópias por Poder no fim da run (média e maior). Enquanto cópias e usos forem a mesma coisa, conta os usos comprados
- [ ] A mesma seed com a mesma política continua dando a mesma run
- [ ] Base com 1.000 runs por política em `.scratch/v11/baseline.txt`, com as mesmas seeds da v10
- [ ] O `CLAUDE.md` descreve o novo comportamento do bot e a base da v11
