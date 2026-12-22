# 13: Medição da etapa 5

**What to build:** medir a run com Embargo e Arca, com o bot e com uma pessoa, e ajustar só o conteúdo desta etapa se ela sair da margem.

**Blocked by:** 02 a 12 (todos os tickets da etapa)

**Bloqueio externo:** etapa 4, 21 (Medição da etapa)

**Encaixe:** etapa 4: a medição dela concluída, para separar o efeito desta etapa do das anteriores

**Área de código:** bot, core (`Balance`), docs

**Status:** ready-for-agent

### Com o bot

- [ ] Relatório das três políticas com 1.000 runs, Brasão 0, salvo na pasta da etapa antes de qualquer ajuste, e outro depois, se houver ajuste
- [ ] Comparação com `.scratch/v9/relatorio-final.txt` e com o relatório final da etapa 4, registrada nas notas: vitória, rodada final e vitórias em Batalha de elite
- [ ] Vitórias dentro da tabela "Dificuldade" do GDD: aleatória 1% a 5%, gulosa 38% a 48%, poupadora 25% a 35%
- [ ] No Reinado, no máximo 10% das runs que venceram passam da rodada 50, e nenhuma chega à 100
- [ ] A vitória com cada Embargo comparada com a dos outros, lembrando que o bot não se prepara: é o pior caso
- [ ] Fora da margem, ajustam-se primeiro as chances e a quantidade da Arca e a antecedência do Embargo; as Ondas, só se isso não bastar
- [ ] As demos `embargo-notice`, `embargo` e `ark` capturadas e conferidas
- [ ] `CLAUDE.md` aponta os relatórios novos

### Com uma pessoa

- [ ] Uma run cronometrada até a Vitória, dentro de 15 a 25 minutos, com o tempo anotado nas notas. Acima de 25, registrar o que mais demorou
- [ ] Nas notas: se o aviso de 2 dias bastou para se preparar, se o Tabuleiro apagado se entende e se a abertura da Arca cansa na terceira vez

O agente faz a parte do bot e deixa a parte da pessoa marcada como pendente, com o passo a passo de como rodar sem mexer no Perfil dela.
