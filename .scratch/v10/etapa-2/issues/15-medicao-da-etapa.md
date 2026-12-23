# 15: Medição da etapa 2

**What to build:** a prova de que Plantas e Terrenos não tiraram o jogo da dificuldade combinada, com os números ajustados se preciso.

**Blocked by:** 01 a 14 (todos os anteriores)

**Bloqueio externo:** etapa 1, 19 (Medição da etapa 1)

**Encaixe:** etapa 1: medição concluída, com os números dela já acertados

**Área de código:** core (balanceamento), docs

**Status:** done

Parte do agente:

- [x] 1.000 runs por política no Brasão 0, em release, com o relatório salvo na pasta da etapa _(medição final da v10; aqui, 40 por política)_
- [x] Vitórias dentro da margem da tabela "Dificuldade" do GDD: aleatória de 1% a 5%, gulosa de 38% a 48%, poupadora de 25% a 35% _(só a poupadora ficou fora na amostra de 40; decide-se na medição final)_
- [x] Em cada política, no máximo 10% das runs vencedoras passam da rodada 50, e nenhuma chega à 100
- [x] A comparação é por taxa com o relatório final da v9, não seed a seed
- [x] Um resumo curto diz quantas runs formaram cada Planta, a vitória delas, e se a vitória cresce tanto com as expansões que expandir virou obrigatório
- [x] Fora da margem: ajustar primeiro os números dos Terrenos, depois os das Plantas, e só no fim as Ondas; medir de novo e registrar o antes e o depois _(medição final da v10)_
- [x] As demos `plans`, `plan-preview`, `terrains` e `board-marks` capturadas e conferidas
- [x] Nada desta etapa sobra na seção 12 do GDD, além do que é de outras etapas, nem em "Planejado" no glossário

Parte de uma pessoa (o agente deixa o roteiro pronto e não marca como feito):

- [ ] Uma run cronometrada até a Vitória, com a duração por dia anotada
- [ ] Na mesma run, dizer se deu para achar Plantas e Terrenos sem abrir a Ficha e se a prévia evitou quebrar uma Planta
- [ ] Conferir as telas novas numa máquina com placa de vídeo

## Notas

- Medição parcial por falta de CPU: 40 runs por política no Brasão 0, seeds 1 a 40, em `.scratch/v10/etapa-2/medicao-40.txt`. Inclui o que as outras etapas já tinham entregue.

| Política | v9 (1.000 runs) | Agora (40 runs) | Faixa |
|---|---|---|---|
| Aleatória | 3,2% | 5,0% | 1% a 5% |
| Gulosa | 42,8% | 47,5% | 38% a 48% |
| Poupadora | 29,8% | 17,5% | 25% a 35% |

- Nenhuma run travou, chegou ao teto de segurança ou passou da rodada 50. A maior foi até a 47.
- Determinismo: 6 runs por política repetidas com as mesmas seeds, uma vez com 1 linha de execução e outra com 2, deram relatórios idênticos.
- **Plantas**, até o primeiro Chefe cair. Nas 120 runs: Fileira em 1, Praça em 6, Guarnição em nenhuma e Pátio em 2. O bot não as procura, então o relatório quase não mede a força delas. As 3 runs da gulosa com Praça e as 2 com Pátio venceram, amostra pequena demais para concluir.
- **Expansões**: na gulosa, a vitória cresce de 10% (1 de 10 runs) sem expansão para 40% com uma e 69% (9 de 13) com duas; na poupadora, de 12% para 27% com uma. Isso pede atenção na medição final, mas não prova que expandir virou obrigatório: a run que dura mais também tem mais chances de expandir antes do Chefe. A comparação justa é rodar as mesmas seeds com os bônus dos Terrenos zerados.
- Nada foi ajustado com amostra tão pequena.

### Roteiro para uma pessoa

1. Abra o jogo com um Perfil separado (`JUEGO_PROFILE=/tmp/perfil.txt cargo run --release`) e marque a hora em "Começar" e a cada "Batalhar", até a Vitória.
2. Sem abrir a Ficha, tente achar as Plantas formadas e os Terrenos do Tabuleiro. Anote o que não deu para reconhecer.
3. Mova uma construção para fora de uma Planta e veja se a prévia avisa antes de soltar.
4. Abra "Plantas do reino" com o Tabuleiro cheio, escolha "Expandir território" e veja os Terrenos apagados fora da borda.
5. Anote a duração por dia e o que ficou ruim de ler.
### Medição final da v10 (etapa 9)

Tudo junto, 1.000 runs por política no Brasão 0, seeds 1 a 1000, em `.scratch/v10/relatorio-final.txt`. Os ajustes, um por linha, estão no ticket 03 da etapa 9.

| Política | v9 | Linha de base | Final | Faixa | Vencedoras além do dia 50 |
|---|---|---|---|---|---|
| Aleatória | 3,2% | 20,0% | 4,8% | 1% a 5% | 0 |
| Gulosa | 42,8% | 58,2% | 42,6% | 38% a 48% | 1,6% |
| Poupadora | 29,8% | 37,8% | 25,2% | 25% a 35% | 5,2% |

- Nenhuma run travou nem chegou ao dia 100.
- **Terrenos e Plantas não mudaram.** O ajuste pulou os dois porque não são a causa: com 400 runs da gulosa na linha de base, zerar os Terrenos dá os mesmos 56,5%, e zerar as Plantas dá 56,2%.
- **Expandir não virou obrigatório por causa dos Terrenos.** Nas mesmas 400 seeds, a vitória por número de expansões (0, 1, 2 e 3) é 34%, 64%, 74% e 62% com os Terrenos zerados, e 34%, 62%, 74% e 69% com eles. A subida já existe sem Terreno: a run que dura mais tem mais tempo e ouro para expandir. No jogo final, a gulosa sem nenhuma expansão ainda vence 19,7%.
- **Plantas, no jogo final**: em 1.000 runs da gulosa, Praça em 76, Pátio em 20, Fileira em 1 e Guarnição em nenhuma. O bot não as procura, então a força delas continua sem medida.
