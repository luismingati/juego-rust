# 21: Medição da etapa

**What to build:** os números da etapa 4: a dificuldade continua na margem, nenhum Pacto é a resposta certa sempre, e a run até a Vitória continua entre 15 e 25 min.

**Blocked by:** 01 (Fila única de escolhas); 02 (Registro de efeitos da run); 03 (A Onda do dia pode mudar no Planejamento); 04 (Níveis de graça numa construção); 05 (A Audiência abre, com o Mercador); 06 (Quando a Audiência abre); 07 (Pactos em vigor na tela); 08 (Pactos de ouro: Agiota e expansão do Mestre de obras); 09 (Pactos de tropas e Poderes: Ferreiro e Desertor); 10 (Pactos de socorro: Abadessa e Decreto da Bruxa); 11 (Escolha do alvo, com o Esquadrão do Desertor); 12 (O Arauto); 13 (O Embaixador: Paz); 14 (A Vidente); 15 (Selos por Pacto: Bruxa e Ferreiro); 16 (O Mestre de obras: dois níveis por uma demolição); 17 (Marcas da Vidente no Tabuleiro); 18 (O Embaixador: Guerra); 19 (Audiência e Vidente no calendário atrasado); 20 (Bot com Pacto forçado e relatório)

**Bloqueio externo:** etapa 3, 16 (Medição da etapa 3)

**Área de código:** bot (relatórios), core (balanceamento), docs

**Status:** ready-for-agent

- [ ] **Agente:** 1.000 runs por política no Brasão 0; vitória dentro da tabela "Dificuldade" (aleatória 1% a 5%, gulosa 38% a 48%, poupadora 25% a 35%) e Reinado no limite de lá. Relatório salvo na pasta da v10
- [ ] **Agente:** 200 runs da gulosa com cada um dos 20 Pactos forçado, contra as mesmas seeds sem forçar. Diferença acima de 15 pontos vira ajuste e nova medição
- [ ] **Agente:** a tabela dos 20 Pactos, com diferença, quantas runs aconteceu e o que mudou, fica nas notas deste ticket; Pacto que quase nunca acontece é apontado, sem conclusão sobre a força dele
- [ ] **Agente:** os ajustes mexem primeiro no conteúdo novo, e os números vão para o balanceamento e para o GDD
- [ ] **Agente:** um cenário no `Sim` ou uma run do bot com muitas seeds confirma que nenhuma fila de escolhas fica presa, com Audiência no mesmo dia de outras escolhas
- [ ] **Agente:** capturas de `audience`, `audience-target`, `seer-marks`, `war` e `pacts` conferidas, com o texto mais longo cabendo na tela
- [ ] **Agente:** GDD e glossário sem nada da etapa 4 como planejado, e a lista de demos do `CLAUDE.md` completa
- [ ] **Pessoa:** uma run cronometrada até a Vitória, com o tempo total e o tempo gasto nas Audiências. Passando de 25 min, sai a Audiência do dia 13, em um ajuste próprio
- [ ] **Pessoa:** dizer se os Pactos ficam claros antes de aceitar e se dá para ver a Onda e o Tabuleiro sem esforço
- [ ] As partes de agente podem ser entregues antes; o ticket só fecha com as duas de pessoa
