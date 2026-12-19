# 14: Lanceiro, arqueiro e monge

Spec: [MVP jogável](../spec.md)

**What to build:** Entram o lanceiro (treinado no quartel, golpe que atinge todos os inimigos em linha à frente), o arqueiro (treinado na arquearia, flecha teleguiada que sempre acerta e some se o alvo morrer) e o monge (treinado no monastério, cura o aliado ferido mais próximo no raio, nunca construções). Arquearia e monastério viram construções. Os mesmos tipos existem do lado inimigo, com o monge inimigo curando inimigos, e passam a ser usados pelas ondas. Até as cartas existirem, um comando de debug libera lanceiros, arquearia e monastério.

**Blocked by:** 06, 07

**Status:** ready-for-agent

- [ ] Teste de simulação: golpe do lanceiro acerta todos os inimigos em linha dentro do alcance.
- [ ] Teste de simulação: flecha do arqueiro acerta alvo em movimento e some se o alvo morrer.
- [ ] Teste de simulação: monge cura o aliado ferido mais próximo e não cura construções.
- [ ] Teste de simulação: monge inimigo cura inimigos.
- [ ] Teste de simulação: sem desbloqueio, os botões de lanceiro, arquearia e monastério ficam indisponíveis.
- [ ] No jogo, cada tipo usa suas animações; o lanceiro ataca na direção certa.
