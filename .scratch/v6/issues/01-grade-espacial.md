# 01: Grade espacial para buscar vizinhos

**What to build:** uma refatoração preparatória, sem mudar o comportamento do jogo. Hoje vários sistemas comparam cada unidade com todas as outras. Uma grade espacial reconstruída uma vez por passo passa a responder "quem está perto de mim" para a busca do inimigo mais próximo, a separação entre unidades e os golpes em área (varredura do lanceiro, explosões). Isso prepara a Batalha em escala da v6.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Recurso de grade espacial reconstruído uma vez por passo com as unidades vivas, consultável por raio, com testes no próprio arquivo (vizinhos dentro do raio, nada fora dele, células vizinhas, unidades na borda)
- [ ] Busca do inimigo mais próximo, separação entre unidades e golpes em área passam a consultar a grade
- [ ] Nenhum comportamento muda: todos os testes existentes continuam passando sem ajuste de expectativa
