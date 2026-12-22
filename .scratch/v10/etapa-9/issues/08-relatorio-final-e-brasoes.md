# 08: Relatório final, outras seeds e Brasões I a V

**What to build:** o relatório definitivo da v10, com o jogo do jeito que vai sair, para a próxima versão comparar. Confere também que o resultado não foi sorte das seeds e que cada Brasão é mais difícil que o anterior.

**Blocked by:** 02 (Selos, Pactos e Presságios sem resposta certa), 03 (Dificuldade e Reinado na faixa da v9), 04 (Textos e nomes consistentes nas telas novas), 05 (FPS da horde com o exército no teto), 06 (Três runs cronometradas até a Vitória), 07 (O que o bot não enxerga)

**Bloqueio externo:** nenhum

**Área de código:** `core` (balance), só para os números apontados no ticket 07; o resto é rodar `bot`.

**Status:** ready-for-agent

- [ ] Os problemas de número anotados no ticket 07 foram ajustados ou recusados, com o motivo nas notas
- [ ] `.scratch/v10/relatorio-final.txt` salvo com as três políticas, 1.000 runs cada, Brasão 0, seeds 1 a 1000, depois da última mudança de número, de teto ou de calendário
- [ ] As metas do ticket 03 continuam valendo nesse relatório. Se não, ajusta-se pela mesma ordem e o relatório é refeito
- [ ] `.scratch/v10/relatorio-final-outras-seeds.txt` com a gulosa em outras 1.000 seeds (`--policy gulosa --seed 1001`): vitória entre 38% e 48%, no máximo 10% das vencedoras além do dia 50 e nenhuma no 100
- [ ] `.scratch/v10/brasao-1.txt` a `brasao-5.txt`, com 400 runs da gulosa cada (`--policy gulosa --runs 400 --crest N`)
- [ ] A vitória cai a cada Brasão, do 0 ao V. Se dois vizinhos ficarem empatados ou invertidos, os dois são medidos com 1.000 runs antes de concluir
- [ ] O Brasão V fica perto da v9 (3,0% em 400 runs) e nenhuma run trava. Zero vitórias no V conta como quebrado: ajusta-se o conteúdo novo, nunca o Brasão
- [ ] Se houve ajuste de efeito aqui, no teto de tropas ou no calendário, os Presságios, Pactos e Selos afetados são medidos de novo como no ticket 02 e ficam dentro dos 15 pontos
- [ ] Tabela nas notas com v9, linha de base e relatório final da v10, e a lista de tudo o que mudou de número na etapa
- [ ] `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando

## Observações

- Se nenhum número mudou desde a última medição de 1.000 runs do ticket 03, o bot é determinístico: copie aquele relatório em vez de rodar de novo.
- Deixe os Brasões e as outras seeds por último, para rodar uma vez só.
