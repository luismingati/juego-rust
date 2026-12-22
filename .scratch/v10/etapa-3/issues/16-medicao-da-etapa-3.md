# 16: Medição da etapa 3

**What to build:** saber se as cartas de Facção mudaram a dificuldade, o desempenho ou a duração da run, e ajustar os números que saíram da meta.

**Blocked by:** todos os outros tickets desta etapa (01 a 15)

**Bloqueio externo:** etapa 1, 05 (Teto de 250 tropas com Força extra); etapa 2, 15 (Medição da etapa 2)

**Encaixe:** etapa 1: o teto de 250 tropas com Força extra, para medir a `horde` no tamanho final. Etapa 2: o relatório de medição dela, como ponto de comparação

**Área de código:** core (`Balance`), bot, debug

**Status:** ready-for-agent

- [ ] **Agente:** 1.000 runs por política no Brasão 0, com o relatório guardado junto dos arquivos da etapa
- [ ] **Agente:** a vitória fica dentro da tabela "Dificuldade" do GDD: aleatória de 1% a 5%, gulosa de 38% a 48%, poupadora de 25% a 35%; o fim do Reinado também. Fora da meta, só números do `Balance` mudam, e a medição é refeita
- [ ] **Agente:** a chance medida bate com 1 em 4, 1 em 2 e certeza. As cartas com oferta baixa demais ou vitória muito fora da média são listadas nas notas, com o ajuste ou o motivo de não ajustar
- [ ] **Agente:** a demo `horde` roda em release offscreen com 250 tropas, 50 convertidos e 250 inimigos, e o FPS fica nas notas com a máquina usada. O cenário mais pesado também cobre a Vira-casaca com várias cópias
- [ ] **Agente:** todas as demos da etapa são capturadas e conferidas: `spoils`, `spoils-drawer`, `faction-cards`, `wide-spoils`, `turncoats` e `royal-copy`
- [ ] **Pessoa:** mede a `horde` em release numa máquina com placa de vídeo. Se o FPS cair demais, o teto desce, como diz o GDD
- [ ] **Pessoa:** joga uma run cronometrada até a Vitória, de 15 a 25 minutos, e anota quanto tempo passa no Espólio e se deu para distinguir os convertidos de relance
- [ ] GDD e glossário não têm mais nada da etapa 3 como planejado, e os números finais batem com o `Balance`
