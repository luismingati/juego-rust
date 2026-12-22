# 15: O bot joga com uma Provação forçada

**What to build:** o comando do bot aceita uma Provação e joga todas as runs com ela. O relatório compara a vitória com a das mesmas seeds sem Provação.

**Blocked by:** 01: A run guarda Casa, regra e Provação

**Bloqueio externo:** nenhum

**Área de código:** bot, comando do bot

**Status:** ready-for-agent

- [ ] Este ticket cria a opção geral de forçar, com o argumento e a comparação no relatório prontos para Presságio (etapa 6) e Pacto (etapa 4)
- [ ] O argumento aceita as seis Provações pelo nome, e um nome errado mostra a lista certa
- [ ] Forçar ignora a condição de 1ª Vitória; sem o argumento, o bot joga com a regra original e sem Provação, e a mesma seed dá a mesma run de antes
- [ ] O relatório diz qual Provação foi forçada e mostra a vitória de cada política com e sem ela, nas mesmas seeds, e a diferença em pontos
- [ ] A mesma seed com a mesma política e Provação dá sempre a mesma run
- [ ] Testes: argumento lido certo e uma run curta em que a Provação chega à configuração da run
- [ ] `CLAUDE.md` e a parte "Bot" do GDD descrevem o argumento
