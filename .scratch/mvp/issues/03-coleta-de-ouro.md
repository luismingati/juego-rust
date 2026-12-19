# 03: Coleta de ouro

Spec: [MVP jogável](../spec.md)

**What to build:** O jogador seleciona um peão e dá clique direito numa pedra de ouro: o peão vai até ela, trabalha, leva uma Carga até o castelo, entrega e repete sozinho. Peão sem ordem fica parado. A run começa com o estado inicial do GDD (castelo, 3 peões, 2 guerreiros, madeira e ouro iniciais), substituindo as unidades de demonstração atuais. Uma faixa de recursos no topo mostra madeira, ouro, carne e população.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Teste de simulação: um peão coletando por N segundos entrega o ouro esperado ao estoque, segundo os números de balanceamento.
- [ ] Teste de simulação: peão sem ordem não coleta.
- [ ] A pedra de ouro perde a quantidade coletada.
- [ ] O estado inicial da run é castelo, 3 peões, 2 guerreiros e os recursos iniciais do balanceamento.
- [ ] No jogo, o peão alterna as animações de andar, trabalhar e carregar, e a faixa de recursos atualiza.
