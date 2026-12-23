# 08: Relatório final, outras seeds e Brasões I a V

**What to build:** o relatório definitivo da v10, com o jogo do jeito que vai sair, para a próxima versão comparar. Confere também que o resultado não foi sorte das seeds e que cada Brasão é mais difícil que o anterior.

**Blocked by:** 02 (Selos, Pactos e Presságios sem resposta certa), 03 (Dificuldade e Reinado na faixa da v9), 04 (Textos e nomes consistentes nas telas novas), 05 (FPS da horde com o exército no teto), 06 (Três runs cronometradas até a Vitória), 07 (O que o bot não enxerga)

**Bloqueio externo:** nenhum

**Área de código:** `core` (balance), só para os números apontados no ticket 07; o resto é rodar `bot`.

**Status:** done

- [ ] Os problemas de número anotados no ticket 07 foram ajustados ou recusados, com o motivo nas notas
- [x] `.scratch/v10/relatorio-final.txt` salvo com as três políticas, 1.000 runs cada, Brasão 0, seeds 1 a 1000, depois da última mudança de número, de teto ou de calendário
- [x] As metas do ticket 03 continuam valendo nesse relatório. Se não, ajusta-se pela mesma ordem e o relatório é refeito
- [x] `.scratch/v10/relatorio-final-outras-seeds.txt` com a gulosa em outras 1.000 seeds (`--policy gulosa --seed 1001`): vitória entre 38% e 48%, no máximo 10% das vencedoras além do dia 50 e nenhuma no 100
- [x] `.scratch/v10/brasao-1.txt` a `brasao-5.txt`, com 400 runs da gulosa cada (`--policy gulosa --runs 400 --crest N`)
- [x] A vitória cai a cada Brasão, do 0 ao V. Se dois vizinhos ficarem empatados ou invertidos, os dois são medidos com 1.000 runs antes de concluir
- [x] O Brasão V fica perto da v9 (3,0% em 400 runs) e nenhuma run trava. Zero vitórias no V conta como quebrado: ajusta-se o conteúdo novo, nunca o Brasão
- [x] Se houve ajuste de efeito aqui, no teto de tropas ou no calendário, os Presságios, Pactos e Selos afetados são medidos de novo como no ticket 02 e ficam dentro dos 15 pontos
- [x] Tabela nas notas com v9, linha de base e relatório final da v10, e a lista de tudo o que mudou de número na etapa
- [x] `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando

## Observações

- Se nenhum número mudou desde a última medição de 1.000 runs do ticket 03, o bot é determinístico: copie aquele relatório em vez de rodar de novo.
- Deixe os Brasões e as outras seeds por último, para rodar uma vez só.

## Notas

- **Os tickets 05, 06 e 07 seguem abertos: são de uma pessoa.** Este relatório saiu antes deles. Se algum número, o teto de tropas ou o calendário mudar por causa deles, o relatório, as outras seeds e os Brasões são refeitos. Por isso o primeiro critério fica em `[ ]`.
- **Relatório final**, 1.000 runs por política, seeds 1 a 1000, Brasão 0. As políticas rodaram em processos separados, e as seções foram juntadas no formato de `--policy todas`.

| Política | | v9 | Linha de base | Final | Meta |
|---|---|---|---|---|---|
| Aleatória | Vitória | 3,2% | 20,0% | **4,8%** | 1% a 5% |
| | Rodada final, todas (média, mediana, maior) | 8,9 / 8 / 30 | 12,1 / 10 / 37 | 9,3 / 9 / 36 | — |
| | Rodada final, vencedoras | 20,6 / 19 / 30 | 23,1 / 22 / 37 | 22,3 / 21 / 36 | — |
| | Vencedoras além do dia 50 | 0 | 0 | 0 | até 10% |
| Gulosa | Vitória | 42,8% | 58,2% | **42,6%** | 38% a 48% |
| | Rodada final, todas | 17,8 / 13 / 79 | 22,6 / 24,5 / 100 | 17,5 / 11 / 64 | — |
| | Rodada final, vencedoras | 28,9 / 28 / 79 | 32,6 / 31 / 100 | 29,3 / 28 / 64 | — |
| | Vencedoras além do dia 50 | 3,3% | 5,0% | 1,6% | até 10% |
| Poupadora | Vitória | 29,8% | 37,8% | **25,2%** | 25% a 35% |
| | Rodada final, todas | 15,7 / 10 / 67 | 19,6 / 10 / 100 | 14,8 / 9 / 66 | — |
| | Rodada final, vencedoras | 32,6 / 30,5 / 67 | 38,1 / 36 / 100 | 34,1 / 32 / 66 | — |
| | Vencedoras além do dia 50 | 5,7% | 15,1% | 5,2% | até 10% |

- **Dentro, mas perto da borda**: a aleatória, do teto; a poupadora, do piso. Com 1.000 runs a margem da poupadora é de uns 3 pontos.
- **Outras seeds** (gulosa, 1001 a 2000): 43,6% de vitória, 9 das 436 vencedoras (2,1%) além do dia 50, maior rodada 93.
- **Brasões**, gulosa:

| Brasão | 0 | I | II | III | IV | V |
|---|---|---|---|---|---|---|
| Vitória | 42,6% | 30,0% | 23,5% | 12,5% | 4,6% | 3,6% |
| Runs | 1.000 | 400 | 400 | 400 | 1.000 | 1.000 |

- O IV e o V saíram invertidos com 400 runs (2,8% e 3,2%), por isso foram a 1.000, e `brasao-4.txt` e `brasao-5.txt` guardam essa medição. O V tem 3,6%, perto dos 3,0% da v9. A diferença entre os dois é pequena porque o V só dobra o preço de trocar a Mão.
- Nenhuma run travou nem chegou ao dia 100 em nenhum dos relatórios.
- Nada mudou depois da medição do ticket 02 além dos quatro Presságios, medidos de novo lá. As Provações estão no ticket 20 da etapa 8.

**Tudo o que mudou de número na etapa**

| Número | Antes | Agora |
|---|---|---|
| Chances da Arca (1, 3 e 5 níveis) | 60%, 30%, 10% | 90%, 8%, 2% |
| Primogênitos | ×2 e ÷2 | ×1,2 e ÷4 |
| Febre do ouro | a cada 20% do ouro da Onda, +100% de cadência | a cada 30%, +50% |
| Maré | +50% e −25% | +30% e −30% |
| Reino pequeno, preço do nível | 50% | 60% |
| Empréstimo | recebe 150 | recebe 100 |
| Carga rara | paga 60 | paga 40 |
| Pontos a mais por rodada depois da 7 | +8 | +11 |
| Vida dos inimigos por rodada | +6% | +8,5% |
| Aceleração da vida no Reinado | 0,10 | 0,13 |
