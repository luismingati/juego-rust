# 01: Choque de linhas por Peso

**What to build:** quando as duas frentes se encontram, elas se empurram por Peso em vez de tremer num bolo. Aliados do mesmo lado não se empurram para fora do alcance do alvo: a sobreposição entre eles se resolve suavemente. Só o contato entre lados opostos aplica empurrão. A frente mais leve recua aos poucos, a uma velocidade proporcional à diferença de Peso, com teto. Com Peso empatado, ela fica parada e só o dano decide. O Peso de quem está logo atrás soma ao da frente, então a fila de trás pressiona sem acotovelar o colega.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Peso por tipo no `Balance`: guerreiro 3, lanceiro 2, arqueiro 1, monge 1; elites ×2; chefe com valor próprio e alto
- [x] Funções puras testadas: soma de Peso de um lado do contato; velocidade de recuo (proporcional, com teto, zero no empate)
- [x] Separação entre aliados suave, sem tirar quem está lutando parado do alcance do alvo
- [x] Contato entre lados opostos empurra a frente mais leve; teste no `Sim`: o lado com mais Peso faz a frente adversária recuar, e com Peso empatado a linha fica parada
- [x] Teste de regressão do tremor no `Sim`: num choque embolado de 8 contra 8 (vida alta para ninguém morrer), o vai-e-vem de cada unidade em 4 s fica abaixo de 2 tiles (hoje passa de 600 px)
- [x] Teste de regressão da pressão no `Sim`: uma fila atrás da frente continua avançando e empurrando, sem ficar parada atrás dos aliados (foi o defeito da tentativa revertida)
- [x] O chefe, com Peso alto, faz a frente aliada recuar
