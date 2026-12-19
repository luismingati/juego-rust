# 08: Inimigos atacam o castelo

Spec: [MVP jogável](../spec.md)

**What to build:** Inimigos marcham até o castelo pelo menor caminho, contornando construções. Prioridade de alvo: unidades dentro do raio, depois torres dentro do raio, e outras construções só quando bloqueiam o caminho; revidam quem os atacar. Sem caminho livre até o castelo, escolhem a construção que bloqueia o caminho de menor custo, derrubam e seguem pela brecha. Castelo, construções e Fundações têm vida; construção destruída libera a grade e some com efeito de fogo ou explosão do pacote.

**Blocked by:** 05, 07

**Status:** ready-for-agent

- [ ] Teste de simulação: inimigo sem obstáculos chega ao castelo e causa dano.
- [ ] Teste de simulação: inimigo contorna casas quando há caminho e não as ataca.
- [ ] Teste de simulação: com o castelo cercado por casas, o inimigo derruba uma casa e passa pela brecha.
- [ ] Teste de simulação: inimigo prefere a unidade dentro do raio à construção.
- [ ] Teste unitário: escolha do obstáculo de menor custo.
- [ ] No jogo, a construção destruída some com efeito.
