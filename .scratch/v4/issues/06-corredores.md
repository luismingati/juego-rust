# 06: Corredores

**What to build:** o Papel Corredor entra no jogo. A Facção Amarela traz cerca de 30% de Corredores, e a Preta passa a incluir cerca de 15%. O Corredor ignora as tropas: contorna a Linha de frente pela ponta e corre para o castelo. As tropas por onde ele passa o atacam sem sair da linha. Encurralado, ele empurra como qualquer unidade de Peso 1. Torres e arqueiros passam a atirar primeiro em Corredores.

**Blocked by:** 05 (Papéis e Sitiantes)

**Status:** done

- [x] Proporção de Corredores da Amarela e da Preta no `Balance`; testes do sorteio atualizados
- [x] Teste no `Sim`: um Corredor diante de tropas não para para lutar e chega ao castelo
- [x] Teste no `Sim`: as tropas atacam o Corredor que passa ao lado sem sair do lugar para persegui-lo
- [x] Corredor encurralado entra no choque com Peso 1
- [x] Prioridade da torre: Corredor, depois Sitiante, depois o mais próximo; testes atualizados
- [x] Prioridade do arqueiro: Corredor que passou da linha no topo; se o ticket 04 ainda não estiver na `main`, deixe a regra pronta numa função pura testada e use-a no tiro atual do arqueiro

**Notas da implementação:**
- `Role::Runner` em `units/role.rs`; proporções em `balance.waves` (`RoleShares.runner`): Amarela 0,3, Preta 0,15 (mais 0,15 de Sitiantes).
- Contorno em `units/runner.rs` (`flank_waypoint`): acha a primeira tropa no corredor até o castelo, junta a fileira (até 2 tiles de profundidade, sem buracos maiores que o Corredor) e manda o Corredor para a ponta mais curta, logo atrás da última fileira. Funciona com tropas soltas hoje e com a Linha de frente do ticket 02.
- Tropas aliadas não perseguem Corredores; batem no que passa no alcance sem andar (`runner_in_reach`). Corredor a até 8 tiles do castelo volta a ser alvo normal, para a Onda não travar.
- Peso: `Role::clash_weight` devolve o Peso do tipo mais leve (arqueiro/monge, 1) para Corredores. O Peso por tipo vem do ticket 01; hoje o Corredor entra na separação como qualquer unidade.
- Arqueiro: `runner_past_the_line` (Corredor atrás da Linha de frente aliada) tem prioridade sobre o alvo atual; usado no tiro atual do arqueiro até o ticket 04.
