# 07: Combate entre tropas

Spec: [MVP jogável](../spec.md)

**What to build:** Inimigos guerreiros vermelhos podem ser criados por um comando de debug. Unidades ganham vida, dano, alcance e intervalo de ataque. Cada tropa aliada tem um Posto; ataca o inimigo mais próximo dentro do raio de detecção, revida quem a atacar de fora do raio se o atacante estiver dentro da Coleira, e ao passar da Coleira larga o alvo e volta ao posto ignorando inimigos. Unidades com vida zero morrem e somem. Ordens: clique direito move ignorando inimigos (destino vira o posto), A + clique direito move atacando, Parar e Segurar posto na barra de comando. Ordem tem prioridade sobre a IA até ser concluída. Sem fogo amigo. Regras conforme o protótipo `prototype/combate-e-ia`.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Teste de simulação: tropa ataca inimigo que entra no raio e o mata.
- [ ] Teste de simulação: tropa que persegue além da Coleira volta ao posto.
- [ ] Teste de simulação: tropa revida atacante de fora do raio dentro da Coleira.
- [ ] Teste de simulação: clique direito faz a tropa passar por inimigos sem parar; A + clique faz parar para lutar.
- [ ] Teste de simulação: Segurar posto impede perseguição.
- [ ] No jogo, ataques usam as animações de ataque e unidades mortas somem.
