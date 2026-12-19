# 06: Decretos e combinações

Spec: [Reino de cartas](../spec.md)

**What to build:** Entram as cartas de Decreto: regras globais e permanentes que se acumulam e combinam entre si e com o Cemitério.

| Decreto | Efeito |
|---|---|
| Pacto de sangue | Cada morte aliada dá +dano a todos até o fim da Batalha |
| Morte explosiva | Aliados explodem ao morrer, com efeito do `Particle FX` |
| Recrutamento | +1 tropa por Esquadrão |
| Espólio de guerra | Ouro por abate em dobro |
| Fúria | Tropas abaixo de 50% de vida batem mais |
| Mártires | A morte de um monge cura em área |
| Vanguarda | A primeira tropa de cada Esquadrão tem vida em dobro |
| Usura | Teto de Juros maior |

A Batalha ganha limites anti-travamento: teto de tropas vivas e teto de gatilhos de morte processados por quadro, sem recursão.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Teste de simulação para cada Decreto.
- [ ] Teste de simulação de combinação: Morte explosiva + Cemitério + Pacto de sangue com 50 tropas termina a Batalha sem estourar os tetos e sem laço infinito.
- [ ] Captura de uma explosão em cadeia.
