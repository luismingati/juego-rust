# 02: Grade do mapa, pathfinding e colisão

Spec: [MVP jogável](../spec.md)

**What to build:** O mapa vira uma grade lógica de tiles com ocupação (grama livre, água, fonte, construção). O castelo e as fontes já existentes ocupam seus tiles. Unidades mandadas para um destino seguem um caminho em 8 direções sem cortar cantos de tiles ocupados, contornando o castelo e as fontes, e se empurram entre si em vez de se sobrepor. Destino em tile ocupado ou na água leva ao tile livre mais próximo.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Testes unitários do pathfinding: caminho reto, desvio de obstáculo, sem cortar cantos, sem caminho possível.
- [ ] Teste de simulação: guerreiro mandado para o outro lado do castelo chega sem atravessá-lo.
- [ ] Teste de simulação: várias unidades mandadas ao mesmo ponto terminam sem sobreposição.
- [ ] No jogo, as unidades contornam o castelo, árvores e pedras visivelmente.
- [ ] A grade expõe consultar ocupação, ocupar e liberar área e achar caminho, para os tickets de construção usarem.
