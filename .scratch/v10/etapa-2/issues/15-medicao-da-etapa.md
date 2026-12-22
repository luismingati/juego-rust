# 15: Medição da etapa 2

**What to build:** a prova de que Plantas e Terrenos não tiraram o jogo da dificuldade combinada, com os números ajustados se preciso.

**Blocked by:** 01 a 14 (todos os anteriores)

**Bloqueio externo:** etapa 1, 19 (Medição da etapa 1)

**Encaixe:** etapa 1: medição concluída, com os números dela já acertados

**Área de código:** core (balanceamento), docs

**Status:** ready-for-agent

Parte do agente:

- [ ] 1.000 runs por política no Brasão 0, em release, com o relatório salvo na pasta da etapa
- [ ] Vitórias dentro da margem da tabela "Dificuldade" do GDD: aleatória de 1% a 5%, gulosa de 38% a 48%, poupadora de 25% a 35%
- [ ] Em cada política, no máximo 10% das runs vencedoras passam da rodada 50, e nenhuma chega à 100
- [ ] A comparação é por taxa com o relatório final da v9, não seed a seed
- [ ] Um resumo curto diz quantas runs formaram cada Planta, a vitória delas, e se a vitória cresce tanto com as expansões que expandir virou obrigatório
- [ ] Fora da margem: ajustar primeiro os números dos Terrenos, depois os das Plantas, e só no fim as Ondas; medir de novo e registrar o antes e o depois
- [ ] As demos `plans`, `plan-preview`, `terrains` e `board-marks` capturadas e conferidas
- [ ] Nada desta etapa sobra na seção 12 do GDD, além do que é de outras etapas, nem em "Planejado" no glossário

Parte de uma pessoa (o agente deixa o roteiro pronto e não marca como feito):

- [ ] Uma run cronometrada até a Vitória, com a duração por dia anotada
- [ ] Na mesma run, dizer se deu para achar Plantas e Terrenos sem abrir a Ficha e se a prévia evitou quebrar uma Planta
- [ ] Conferir as telas novas numa máquina com placa de vídeo
