# 02: Inimigo separado do sprite

**What to build:** cada inimigo da Onda aponta para uma aparência (folhas de sprite, tingimento e escala), e a view lê só a aparência. Hoje todas apontam para as unidades do pacote. Prepara os Chefes e, no futuro, classes novas de inimigos com arte própria. Nada muda na tela.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] O tipo de um inimigo e a aparência dele são dados separados
- [ ] Trocar a aparência de um inimigo não exige mexer em regra de combate, IA ou Onda, e um teste mostra isso
- [ ] Tingimento de Traço e clarão de golpe continuam funcionando por cima da aparência
- [ ] Capturas das demos `battle`, `boss` e `traits` iguais às de antes
- [ ] A prévia da Onda usa a mesma aparência
