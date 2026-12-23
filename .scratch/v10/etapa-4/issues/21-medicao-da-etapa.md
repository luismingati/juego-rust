# 21: Medição da etapa

**What to build:** os números da etapa 4: a dificuldade continua na margem, nenhum Pacto é a resposta certa sempre, e a run até a Vitória continua entre 15 e 25 min.

**Blocked by:** 01 (Fila única de escolhas); 02 (Registro de efeitos da run); 03 (A Onda do dia pode mudar no Planejamento); 04 (Níveis de graça numa construção); 05 (A Audiência abre, com o Mercador); 06 (Quando a Audiência abre); 07 (Pactos em vigor na tela); 08 (Pactos de ouro: Agiota e expansão do Mestre de obras); 09 (Pactos de tropas e Poderes: Ferreiro e Desertor); 10 (Pactos de socorro: Abadessa e Decreto da Bruxa); 11 (Escolha do alvo, com o Esquadrão do Desertor); 12 (O Arauto); 13 (O Embaixador: Paz); 14 (A Vidente); 15 (Selos por Pacto: Bruxa e Ferreiro); 16 (O Mestre de obras: dois níveis por uma demolição); 17 (Marcas da Vidente no Tabuleiro); 18 (O Embaixador: Guerra); 19 (Audiência e Vidente no calendário atrasado); 20 (Bot com Pacto forçado e relatório)

**Bloqueio externo:** etapa 3, 16 (Medição da etapa 3)

**Área de código:** bot (relatórios), core (balanceamento), docs

**Status:** done

- [x] **Agente:** 1.000 runs por política no Brasão 0; vitória dentro da tabela "Dificuldade" (aleatória 1% a 5%, gulosa 38% a 48%, poupadora 25% a 35%) e Reinado no limite de lá. Relatório salvo na pasta da v10
- [x] **Agente:** 200 runs da gulosa com cada um dos 20 Pactos forçado, contra as mesmas seeds sem forçar. Diferença acima de 15 pontos vira ajuste e nova medição
- [x] **Agente:** a tabela dos 20 Pactos, com diferença, quantas runs aconteceu e o que mudou, fica nas notas deste ticket; Pacto que quase nunca acontece é apontado, sem conclusão sobre a força dele
- [x] **Agente:** os ajustes mexem primeiro no conteúdo novo, e os números vão para o balanceamento e para o GDD
- [x] **Agente:** um cenário no `Sim` ou uma run do bot com muitas seeds confirma que nenhuma fila de escolhas fica presa, com Audiência no mesmo dia de outras escolhas
- [x] **Agente:** capturas de `audience`, `audience-target`, `seer-marks`, `war` e `pacts` conferidas, com o texto mais longo cabendo na tela
- [x] **Agente:** GDD e glossário sem nada da etapa 4 como planejado, e a lista de demos do `CLAUDE.md` completa. (GDD e glossário feitos; falta o coordenador juntar as frases no `CLAUDE.md`)
- [ ] **Pessoa:** uma run cronometrada até a Vitória, com o tempo total e o tempo gasto nas Audiências. Passando de 25 min, sai a Audiência do dia 13, em um ajuste próprio
- [ ] **Pessoa:** dizer se os Pactos ficam claros antes de aceitar e se dá para ver a Onda e o Tabuleiro sem esforço
- [ ] As partes de agente podem ser entregues antes; o ticket só fecha com as duas de pessoa

## Notas

- Medição parcial, por falta de CPU: 40 runs por política no Brasão 0, seeds 1 a 40, em `.scratch/v10/etapa-4/medicao-40.txt`. Inclui o que as outras etapas já tinham entregue. Os quatro primeiros critérios ficam abertos para a medição final da v10: as 1.000 runs, as 200 runs da gulosa com cada Pacto forçado, a tabela de diferenças e os ajustes.

| Política | v9 (1.000 runs) | Etapa 3 (40 runs) | Agora (40 runs) | Faixa |
|---|---|---|---|---|
| Aleatória | 3,2% | 7,5% | 10,0% | 1% a 5% |
| Gulosa | 42,8% | 57,5% | 52,5% | 38% a 48% |
| Poupadora | 29,8% | 45,0% | 35,0% | 25% a 35% |

- A aleatória e a gulosa estão acima da faixa, e a poupadora, no limite. Com 40 runs a margem é larga, mas a medição da etapa 3 aponta para o mesmo lado. A gulosa e a poupadora recusam toda Audiência, então o excesso delas não vem dos Pactos. Nada foi ajustado.
- Passaram da rodada 50: 2 de 21 vitórias da gulosa (9,5%) e 2 de 14 da poupadora (14,3%; o limite é 10%). A maior chegou à 71.
- Os 20 Pactos foram oferecidos. Só a aleatória aceita, e nela cada Pacto foi aceito de 0 a 6 vezes: não dá para dizer qual é forte ou fraco. A Guerra não foi aceita nenhuma vez nesta amostra; só os testes a cobrem. A Marca na bigorna é a menos oferecida (1 na aleatória e 8 na gulosa), provavelmente porque pede 150 de ouro.
- Nenhuma das 120 runs travou. A aleatória, repetida com 8 seeds, deu relatórios idênticos.
- Uma primeira medição foi iniciada antes de o 3/16 estar pronto e interrompida. Os números daqui são da repetição, feita depois dele.
- Capturas conferidas: `audience`, `audience-target`, `seer-marks`, `war` e `pacts`. Os textos mais longos cabem. Dois pontos de aparência ficam para a pessoa avaliar: na escolha do alvo, a faixa do topo cobre o fim do botão "Plantas do reino", que está desligado; com 6 Pactos em vigor, a lista cobre parte do castelo e do Tabuleiro.
- As frases das demos e do `--force` para o `CLAUDE.md` estão em `.scratch/v10/demos/`.
- Pendente de uma pessoa: a run cronometrada e a clareza dos Pactos.
### Medição final da v10 (etapa 9)

Tudo junto, 1.000 runs por política no Brasão 0, seeds 1 a 1000, em `.scratch/v10/relatorio-final.txt`. Os ajustes, um por linha, estão no ticket 03 da etapa 9.

| Política | v9 | Linha de base | Final | Faixa | Vencedoras além do dia 50 |
|---|---|---|---|---|---|
| Aleatória | 3,2% | 20,0% | 4,8% | 1% a 5% | 0 |
| Gulosa | 42,8% | 58,2% | 42,6% | 38% a 48% | 1,6% |
| Poupadora | 29,8% | 37,8% | 25,2% | 25% a 35% | 5,2% |

- Nenhuma run travou nem chegou ao dia 100.
- **Pactos forçados**: a tabela dos 20, com vitória, diferença e em quantas runs cada um aconteceu, está em `.scratch/v10/forcados.txt`. Dois passavam dos 15 pontos e mudaram: o Empréstimo paga 100 em vez de 150 (+24,5 para +14,5), e a Carga rara custa 40 em vez de 60 (−17,5 para −11,8).
- Nenhum Pacto quase não acontece: o menos aceito, Marca na bigorna, saiu em 102 das 200 runs, porque pede 150 de ouro.
- Os textos das demos e do `--force` já estão no `CLAUDE.md`.
