# 05: Marcos do Grito de guerra

**What to build:** o Grito de guerra dura mais com 5 cópias, sai sozinho uma vez por Batalha com 10 e também acelera os ataques com 20.

**Blocked by:** 04 (Marcos na tela e os da Chuva de flechas)

**Área de código:** cards, units, documentação

**Status:** done

- [x] Com 5 cópias dura 15 s
- [x] Com 10, um Grito de guerra sai sozinho no Grito que abre a Batalha e não gasta uso, uma vez por Batalha
- [x] O Embargo Silêncio impede o Grito automático
- [x] Com 20, também dá +30% de cadência, que não cresce com as cópias
- [x] Nas tropas sob os Tambores de guerra, nem o automático nem o usado somam
- [x] Um cenário no `Sim` por marco, com 1 cópia a menos e com a cópia do marco
- [x] Os marcos aparecem na carta e no painel; GDD atualizado

## Notas da implementação

- **`WarCryBuff`** guarda dois Gritos: o do Poder (`cast`) e o dos Tambores (`drums`). `damage_factor`, `speed_factor` e a cadência leem o maior dos dois. Quando o do Poder acaba, a tropa sob os Tambores volta ao Grito deles.
- **Mudou nos Tambores**: antes, usar o Poder não fazia nada nessas tropas. Agora, com 6 cópias ou mais, elas recebem o dano maior enquanto o Poder durar, e com 20, a cadência. É a regra de "Casos de borda" da spec.
- **Automático**: `cry_with_the_battle` lê a mensagem `BattleCry`, no mesmo passo, e chama `release`. Sai com a força e os marcos das cópias, mesmo sem usos restantes. No sandbox não há Grito de abertura, então ele não sai.
- **Usar durante o automático** recomeça o tempo, como já era com dois usos seguidos.
- **Cadência**: segue o caminho da Vigília e da Maré (`hastened`), que acelera a recarga do golpe. Por isso vale também para a cura dos Monges e multiplica com a Oficina.
- **Bot**: gasta todos os usos no Grito, junto com o automático, então a medição do ticket 10 não mostra o ganho do marco de 10 cópias.
- Conferido em captura, com 9 cópias na demo `power-marks`: carta com o marco em destaque e painel com o de 5 aceso.
