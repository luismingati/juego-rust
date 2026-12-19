# 04: Madeira, carne e esgotamento de fontes

Spec: [MVP jogável](../spec.md)

**What to build:** Árvores e ovelhas viram fontes coletáveis do mesmo jeito que o ouro (madeira e carne). Toda fonte tem quantidade limitada: a pedra de ouro encolhe pelos 6 estágios visuais e some ao esgotar; a árvore vira toco; a ovelha morre ao ser abatida. Quando a fonte esgota, o peão procura sozinho a fonte mais próxima do mesmo tipo dentro de um raio e, se não houver, fica parado.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Teste de simulação: peão coletando madeira e carne entrega ao estoque correto.
- [ ] Teste de simulação: ao esgotar a fonte, o peão passa para a mais próxima do mesmo tipo.
- [ ] Teste de simulação: sem fonte do mesmo tipo por perto, o peão fica parado.
- [ ] Teste unitário: estágio visual da pedra de ouro em função da quantidade restante.
- [ ] No jogo, a pedra encolhe, a árvore vira toco e a ovelha some.
