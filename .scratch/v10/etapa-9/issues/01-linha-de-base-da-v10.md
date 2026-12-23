# 01: Linha de base da v10 e origem de cada desvio

**What to build:** a medição da v10 inteira antes de qualquer ajuste, para saber onde o jogo ficou fora das metas e qual conteúdo novo causou cada desvio. Nenhum número do jogo muda aqui.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** etapa 8, 20 (Medição da etapa 8)

**Encaixe:** etapas 1 a 8: todo o conteúdo da v10 implementado, com testes passando; o bot jogando o conteúdo novo; e a opção de forçar um Presságio ou um Pacto (etapas 4 e 6).

**Área de código:** nenhuma mudança que fique; o trabalho é rodar `bot`.

**Status:** done

- [x] `.scratch/v10/baseline.txt` salvo antes de qualquer ajuste, com as três políticas, 1.000 runs cada, Brasão 0 e seeds 1 a 1000:
      `cargo run --release --features sim --example balance_bot -- --runs 1000 --policy todas --crest 0 --out .scratch/v10/baseline.txt`
- [x] As notas dizem de qual commit saiu a linha de base
- [x] Tabela nas notas comparando com `.scratch/v9/relatorio-final.txt`, por política: vitória, rodada final (média, mediana e maior), runs vencedoras que passaram do dia 50 e que chegaram ao 100, e ouro parado no Reinado
- [x] Cada valor marcado como dentro ou fora das metas da tabela "Dificuldade": aleatória 1% a 5%, gulosa 38% a 48%, poupadora 25% a 35%; no Reinado, em cada política, no máximo 10% das vencedoras passam do dia 50 e nenhuma chega ao 100
- [x] Para cada valor fora da meta, as notas dizem qual conteúdo novo puxou. A pista vem dos relatórios de fim de etapa; a prova, de uma versão descartável do bot ou do jogo com aquele conteúdo desligado, com pelo menos 200 runs e as mesmas seeds
- [x] Sem nenhum valor fora, as notas ainda registram em que etapa a taxa de cada política mais mudou
- [x] Travamento, run presa ou lentidão anormal achados na medição são corrigidos antes, e a linha de base é refeita. As correções ficam em commit separado, com teste
- [x] Nada descartável fica no repositório

## Observações

- Rode em segundo plano. Na v8, três mil runs levaram uns 37 minutos com 6 threads. A v10 tem até 250 tropas e deve ser mais lenta.
- A linha de base sai uma vez só. Os tickets 02 e 03 comparam com ela, sem refazê-la.
- O mesmo conteúdo pode mudar a sequência do sorteio. Compare taxas, não seed a seed.

## Notas

- **Commit**: `c0d1394`, seeds 1 a 1000, Brasão 0. As três políticas rodaram em processos separados, para sobreviver a uma queda da máquina, e as seções foram juntadas no formato de `--policy todas`.
- **Velocidade**: em 40 runs da gulosa, 6,5 s de CPU por run contra 5,4 s da v9, com runs mais longas (rodada média 20,9 contra 17,9). Nenhuma run travou.

| Política | | v9 | v10 antes do ajuste | Meta | |
|---|---|---|---|---|---|
| Aleatória | Vitória | 3,2% | 20,0% | 1% a 5% | **fora** |
| | Rodada final, todas (média, mediana, maior) | 8,9 / 8 / 30 | 12,1 / 10 / 37 | — | |
| | Vencedoras além do dia 50; no 100 | 0; 0 | 0; 0 | até 10%; 0 | dentro |
| | Ouro parado no Reinado (média, mediana) | 369 / 101,5 | 174 / 35 | — | |
| Gulosa | Vitória | 42,8% | 58,2% | 38% a 48% | **fora** |
| | Rodada final, todas | 17,8 / 13 / 79 | 22,6 / 24,5 / 100 | — | |
| | Vencedoras além do dia 50; no 100 | 14 (3,3%); 0 | 29 (5,0%); 2 | até 10%; 0 | **fora** (o 100) |
| | Ouro parado no Reinado | 16.726 / 9 | 20.349 / 8 | — | |
| Poupadora | Vitória | 29,8% | 37,8% | 25% a 35% | **fora** |
| | Rodada final, todas | 15,7 / 10 / 67 | 19,6 / 10 / 100 | — | |
| | Vencedoras além do dia 50; no 100 | 17 (5,7%); 0 | 57 (15,1%); 1 | até 10%; 0 | **fora** |
| | Ouro parado no Reinado | 10.328 / 441 | 23.572 / 460,5 | — | |

**De onde vem a vitória a mais**, com 400 runs nas seeds 1 a 400, a run encerrada na Vitória e só aquele conteúdo desligado:

| Desligado | Gulosa | Poupadora | Aleatória |
|---|---|---|---|
| nada | 56,5% | 41,8% | 21,0% |
| Arca | 43,8% | 33,5% | 8,0% |
| Cartas de Facção | 60,8% | 43,0% | 24,8% |
| Selos | 55,2% | — | 21,0% |
| Terrenos | 56,5% | — | 22,2% |
| Plantas | 56,2% | — | 20,8% |
| Embargo | 68,2% | — | 28,0% |
| Pira, Alicerces, Espólio das ruínas e Traçado régio | 59,5% | — | — |
| Presságios (nenhum aceito) | recusa sempre | recusa sempre | 11,2% |
| Pactos (nenhum aceito) | recusa sempre | recusa sempre | 20,0% |
| Arca, Presságios e Pactos | — | — | 4,0% |

- A **Arca** é a causa nas três políticas. Na aleatória, os **Presságios** somam outro tanto, porque ela aceita 3 em cada 4; Primogênitos sozinho dá 39,5%.
- O Embargo puxa para o outro lado: sem ele o jogo estaria uns 10 pontos mais fácil.

**De onde vem o Reinado longo**, na poupadora, com 400 runs inteiras:

| Desligado | Vencedoras além do dia 50 |
|---|---|
| nada (1.000 runs) | 15,1% |
| Ameias e Armaria | 19,2% |
| Arca | 17,9%, 2 no teto 100 |
| Embargo | 14,6% |
| Cartas de Facção | 3,5% |
| Facção, Selos, Terrenos, Plantas e cartas novas | 2,9% |

- As **cartas de Facção** alongam o Reinado. As Obras de segundo grau, que eram a suspeita, não.
