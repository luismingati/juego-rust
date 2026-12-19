# 03: Zona de interceptação e defesa do castelo

**What to build:** a Linha de frente não sai caçando inimigos pelo mapa. Ela espera na Linha de reunião e avança só até o limite da Zona de interceptação para enfrentar a Investida. Se um inimigo passa desse limite rumo ao castelo, a frente mais próxima recua para defendê-lo. Sem inimigo a interceptar, todos voltam à Linha de reunião em formação.

**Blocked by:** 02 (Formação da Linha de frente)

**Status:** ready-for-agent

- [ ] Largura da Zona de interceptação no `Balance` (algo como 6 tiles)
- [ ] Teste no `Sim`: um inimigo parado além da Zona de interceptação não atrai a Linha de frente
- [ ] Teste no `Sim`: um inimigo dentro da Zona de interceptação é enfrentado pela linha
- [ ] Teste no `Sim`: um inimigo que passa da Zona de interceptação rumo ao castelo faz a frente mais próxima recuar para defendê-lo
- [ ] Teste no `Sim`: sem inimigos, a tropa volta à Linha de reunião em formação
- [ ] Os testes atuais de reagrupamento na Linha de reunião continuam passando ou são atualizados para a nova regra
