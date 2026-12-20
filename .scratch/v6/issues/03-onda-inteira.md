# 03: A Onda entra inteira por uma única entrada

**What to build:** a Onda deixa de chegar em Investidas. Todos os inimigos da rodada entram juntos pela única entrada da direita. Acabam o atraso entre Investidas e as entradas extras liberadas por rodada ou pelo Brasão III. A prévia da Onda para de falar em entradas. O Brasão III passa a dar +25% de unidades na Onda, e o texto do Conselho muda junto.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] O plano da Onda é uma lista única de inimigos, sem Investidas, atrasos nem pontos de entrada; todos surgem juntos pela entrada da direita no início da Batalha
- [ ] Prévia da Onda sem menção a entradas
- [ ] Brasão III: "+25% de unidades na Onda" (valor no balanço dos Brasões), com teste no `Sim` comparando o número de inimigos com e sem o Brasão
- [ ] Testes do sorteio da Onda (Facção, Papéis, elites, chefe) continuam valendo para a lista única
- [ ] Termo "Investida" removido do código (identificadores) e dos textos
