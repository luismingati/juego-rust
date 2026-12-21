# 13: Cartas que crescem

**What to build:** três cartas Raras que acumulam valor permanente durante a run, sem teto (ADR 0002): Crônica de guerra (Decreto: dano a cada Onda eliminada sem Vazamento), Arena (Melhoria, Cruz: dano a cada 10 abates das construções na área) e Banco real (Decreto: renda fixa a cada Espólio em que os Juros batem o teto).

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Crônica de guerra cresce quando a Onda é eliminada sem Vazamento, inclusive pela Exaustão dos dois lados, e não cresce com Vazamento
- [ ] Arena cresce a cada 10 abates das construções na Cruz, pela regra única de autoria; com Troféus, cada abate conta em dobro
- [ ] O acumulado da Arena fica com ela e a acompanha quando ela troca de Lote (uma Melhoria só muda de Lote quando uma construção é movida para cima dela)
- [ ] Banco real cresce em cada Espólio em que os Juros recebidos chegam ao teto; com a Lendária Tesouro do Rei, sem teto, não cresce; o Espólio passa a guardar se o teto foi atingido
- [ ] Cópias repetidas do mesmo Decreto crescem juntas: o ganho de cada gatilho é multiplicado pelo número de cópias
- [ ] Nenhuma das três tem teto de valor, e o acumulado vale a run inteira e é zerado na run nova
- [ ] A Ficha mostra o acumulado da Arena e o efeito dela nas construções; o acumulado dos dois Decretos aparece na lista de Decretos ativos
- [ ] Arena entra no Arquétipo de Abate e Banco real no de Ouro; os dois Decretos entram nas escolhas de Decreto
- [ ] Preços de primeira estimativa no balanceamento
- [ ] Cenários no `Sim` para o crescimento e o não crescimento de cada carta; testes puros do crescimento
- [ ] GDD atualizado: a regra de crescimento e as três cartas no catálogo
