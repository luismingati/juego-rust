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

**Status:** done

- [x] Teste de simulação para cada Decreto.
- [x] Teste de simulação de combinação: Morte explosiva + Cemitério + Pacto de sangue com 50 tropas termina a Batalha sem estourar os tetos e sem laço infinito.
- [x] Captura de uma explosão em cadeia.

## Notas da implementação

- Decretos em `src/cards/decrees.rs` (`Decree`, `Decrees` com contagem, `DecreeBalance` e funções puras). Repetir um Decreto acumula: cada cópia soma o efeito.
- Efeitos de Batalha em `src/units/decree_effects.rs`: fila de gatilhos de morte (`DeathTriggerQueue`) processada com teto por passo (`Balance::limits.max_death_triggers_per_step`) e tamanho máximo, sem recursão (gatilhos só nascem de `UnitDied` de aliados); teto de tropas aliadas vivas (`limits.max_allied_troops`, consultado por `troop_room`, inclusive ao gerar Esquadrões).
- Explosões só ferem inimigos; Mártires só curam aliados. Vanguarda é a tropa mais à frente (maior x) de cada Esquadrão.
- Usura: `interest_cap(decrees, balance)` está pronto para o ticket 07, mas a carta fica fora do sorteio e é recusada (`Ainda não disponível`) enquanto os Juros não existirem; para liberar, tirar a restrição de `decree_dealable`.
- O teste de combinação simula o Cemitério com um componente de ressurreição pendente criado no próprio teste, respeitando `troop_room`.
- Captura: `JUEGO_DEMO=chain`.
