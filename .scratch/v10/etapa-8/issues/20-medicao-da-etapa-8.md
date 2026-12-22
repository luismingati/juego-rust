# 20: Medição da etapa 8

**What to build:** confere que a run comum continua na faixa de dificuldade da v10, descobre quais Provações podem ser vencidas e fecha a documentação da etapa.

**Blocked by:** 04: Regras alternativas do Arco e da Fé; 06: Cartas exclusivas: Muralha viva e Olho de águia; 07: Cartas exclusivas: Mesada e Procissão; 10: Provação: Peso do ouro; 14: A Provação na run e o que foi liberado nas telas finais; 15: O bot joga com uma Provação forçada; 16: Presságios na aba Provações; 17: Integração com Selos e cartas de Facção; 18: Integração com a Audiência; 19: Integração com Embargo, Arca e Obras de segundo grau

**Bloqueio externo:** etapa 7, 18 (Medição da etapa 7)

**Área de código:** bot, core (números), docs

**Status:** ready-for-agent

- [ ] 1.000 runs por política no Brasão 0, comparadas com `.scratch/v9/relatorio-final.txt`: aleatória entre 1% e 5%, gulosa entre 38% e 48%, poupadora entre 25% e 35%; no Reinado, no máximo 10% das runs vencedoras passam do dia 50, e nenhuma chega ao 100
- [ ] 200 runs da gulosa com cada uma das seis Provações, com a diferença para as mesmas seeds sem Provação; o relatório é salvo na pasta da etapa
- [ ] Provação não tem faixa: a que der zero vitórias vai para a lista de conferência de uma pessoa, sem mudar de regra
- [ ] Se a run comum sair da faixa, ajusta-se primeiro o conteúdo novo; o que mudou fica nas notas
- [ ] As demos da etapa foram conferidas em imagem: `council`, `council-kingdom`, `council-trials`, `council-trials-locked`, `trial-weight` e `mastery-unlock`
- [ ] "Maestria de Casa", "Provações" e "Tela do Conselho" saem da seção 12 do GDD, junto do que mais já foi implementado nela; o glossário não tem termo desta etapa em "Planejado"
- [ ] **Precisa de uma pessoa** (não trava os itens acima): uma run cronometrada até a Vitória, entre 15 e 25 min
- [ ] **Precisa de uma pessoa**: uma run com cada regra alternativa e uma tentativa de cada Provação que o bot não venceu, porque o bot só joga a regra original
- [ ] **Precisa de uma pessoa**: ver se o Conselho novo se entende na primeira run
