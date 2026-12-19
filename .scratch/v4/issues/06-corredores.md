# 06: Corredores

**What to build:** o Papel Corredor entra no jogo. A Facção Amarela traz cerca de 30% de Corredores, e a Preta passa a incluir cerca de 15%. O Corredor ignora as tropas: contorna a Linha de frente pela ponta e corre para o castelo. As tropas por onde ele passa o atacam sem sair da linha. Encurralado, ele empurra como qualquer unidade de Peso 1. Torres e arqueiros passam a atirar primeiro em Corredores.

**Blocked by:** 05 (Papéis e Sitiantes)

**Status:** ready-for-agent

- [ ] Proporção de Corredores da Amarela e da Preta no `Balance`; testes do sorteio atualizados
- [ ] Teste no `Sim`: um Corredor diante de tropas não para para lutar e chega ao castelo
- [ ] Teste no `Sim`: as tropas atacam o Corredor que passa ao lado sem sair do lugar para persegui-lo
- [ ] Corredor encurralado entra no choque com Peso 1
- [ ] Prioridade da torre: Corredor, depois Sitiante, depois o mais próximo; testes atualizados
- [ ] Prioridade do arqueiro: Corredor que passou da linha no topo; se o ticket 04 ainda não estiver na `main`, deixe a regra pronta numa função pura testada e use-a no tiro atual do arqueiro
