# 04: Retaguarda

**What to build:** arqueiros e monges ficam atrás da Linha de frente e nunca lutam corpo a corpo. Se um inimigo alcança a Retaguarda, o arqueiro recua mantendo distância enquanto atira, o monge foge para trás da linha e a tropa da frente mais próxima vem socorrer. O arqueiro atira primeiro em quem ameaça a Retaguarda; fora isso, no inimigo da frente adversária mais próximo do centro do choque. O monge cura só quem está ao alcance a partir de trás da linha enquanto houver choque, e procura feridos no campo todo entre Investidas.

**Blocked by:** 02 (Formação da Linha de frente)

**Status:** ready-for-agent

- [ ] Função pura de prioridade de tiro do arqueiro, com testes: ameaça à Retaguarda antes do centro do choque; deixar um ponto de extensão para o Corredor do ticket 06 entrar no topo
- [ ] Teste no `Sim`: um inimigo que alcança um arqueiro faz o arqueiro recuar atirando
- [ ] Teste no `Sim`: um inimigo que alcança um monge faz o monge fugir para trás da linha
- [ ] Teste no `Sim`: a tropa da frente mais próxima vai socorrer a Retaguarda alcançada
- [ ] Teste no `Sim`: durante o choque, o monge não atravessa a linha para curar
- [ ] O teste atual do monge que cura além da própria visão continua valendo para o período entre Investidas
- [ ] O teste atual de a Retaguarda acompanhar a frente além da Linha de reunião continua passando
