# 14: Medição da etapa 6

**What to build:** os números dos Presságios conferidos com o bot e a duração conferida por uma pessoa, com os ajustes feitos e registrados.

**Blocked by:** 02 (A tela da escolha, o sorteio e a liberação); 03 (O Presságio no topo da tela e na tela final); 04 (Maré e o fator de cadência das tropas); 05 (Febre do ouro); 06 (Sem volta e a Mão de 7 cartas); 07 (Reino pequeno); 08 (Primogênitos); 09 (Segunda vida); 10 (Tempestade); 11 (Olhos vendados); 12 (Os Presságios junto com Selos, Terrenos, Espólio novo e Pactos); 13 (Forçar um Presságio no bot)

**Bloqueio externo:** etapa 5, 13 (Medição da etapa 5)

**Área de código:** bot, core (números do `Balance`), docs

**Status:** done

- [x] Os oito Presságios estão ligados no sorteio, e a marca de "já tem efeito" do ticket 01 sai do código
- [ ] 1.000 runs por política no Brasão 0, comparadas com a tabela "Dificuldade" do GDD: aleatória entre 1% e 5%, gulosa entre 38% e 48%, poupadora entre 25% e 35%; no máximo 10% das vencedoras passam da rodada 50, e nenhuma chega à 100
- [ ] 200 runs da gulosa por Presságio forçado, os oito, contra a mesma política sem forçar, nas mesmas seeds
- [ ] Diferença acima de 15 pontos vira ajuste no número do próprio Presságio, com nova medição; as Ondas não mudam
- [ ] Olhos vendados: o relatório registra que o bot só mede o prêmio em dobro, e não o custo de não ver a Onda
- [ ] Relatórios salvos na pasta da etapa, com um resumo do que mudou
- [ ] GDD: não sobra regra de Presságio na seção da v10 planejada, e os números finais batem com o `Balance`
- [ ] **Precisa de uma pessoa**: uma run cronometrada até a Vitória, com Presságio, entre 15 e 25 min
- [ ] **Precisa de uma pessoa**: uma run com Olhos vendados, dizendo se o prêmio em dobro paga o custo
- [ ] **Precisa de uma pessoa**: a leitura do aviso da Maré e da Febre do ouro durante a Batalha

## Notas para quem implementa

- O agente faz a parte do bot e deixa os três itens de pessoa abertos, com o que observar em cada um.

## Notas

- Medido junto com a linha de base da v10, `.scratch/v10/baseline.txt` (1.000 runs por política e 200 da gulosa por Presságio, na etapa 9). A etapa 6 não rodou medição própria. Os critérios `[ ]` acima dependem desses números.
- Para ler o resultado de Olhos vendados: o bot só mede o prêmio em dobro. Ele não olha a Onda para decidir, então o custo de não ver não aparece na taxa de vitória.
- O GDD já tem as regras na seção "Presságios", com os números iguais aos do `Balance`. Se a medição mudar algum, a tabela muda junto.
- Conferidas em captura, com o jogo já integrado: `omen`, `omen-hud`, `blindfold`, `seven-cards` e `victory`. O determinismo é coberto por teste: a mesma run com cada um dos oito Presságios dá o mesmo registro duas vezes, sem travar.
- **O que uma pessoa observa**:
  - Run cronometrada: tempo do "Começar" até a Vitória, e o que mais demorou se passar de 25 min.
  - Olhos vendados: se o jogador sente falta da composição ao posicionar as construções e se o prêmio em dobro compensa.
  - Maré e Febre do ouro: se dá para ler o aviso no topo durante a luta, também a 2× e 4×, e se a troca de fase da Maré é notada.
