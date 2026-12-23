# 19: Integração com Embargo, Arca e Obras de segundo grau

**What to build:** fecha os casos que restam entre as Provações, os prêmios da elite e as Obras do Reinado.

**Blocked by:** 09: Provação: Sem lei; 11: Provação: Terra arrasada; 12: Provação: Reino de vidro

**Bloqueio externo:** etapa 5, 07 (Embargo Jejum); etapa 5, 10 (Embargo e Arca na carta do Espólio); etapa 7, 05 (Chancelaria); etapa 7, 17 (As 17 Fusões juntas)

**Encaixe:** etapa 3: carta única da elite na Tela do Espólio; etapa 5: Embargo e Arca; etapa 7: Chancelaria e as Fusões novas

**Área de código:** rounds, buildings (Obras), ui (Espólio)

**Status:** done

- [x] Com Sem lei, a carta da elite no Espólio promete Rara e Arca, e a Arca abre sem esperar uma escolha de Decreto
- [x] Com Sem lei, a Chancelaria não pode ser comprada e o painel mostra o motivo; o bot a pula
- [x] Com Terra arrasada, os níveis da Arca entram normalmente e podem ser perdidos no Espólio seguinte; nenhuma escolha feita reabre
- [x] O Embargo "Um de cada", os Primogênitos e a Terra arrasada usam a mesma ordem de chegada no desempate
- [x] A Fusão que pede um Decreto fora da run não mostra dica nem brilho de Ingrediente; vale para Sem lei e para a Usura na Moeda sem Juros
- [x] Com Mão única e o Embargo Portões fechados no mesmo dia, a recusa mostrada é a do Embargo
- [ ] Cenários no `Sim` para cada item; GDD com a regra da Chancelaria

## Notas

A ordem de chegada é a de `src/board/seniority.rs` (`leading_lot`), usada pelo Um de cada e pela Terra arrasada. Os Primogênitos ainda não existem: o ticket 08 da etapa 6 já exige a mesma função. As dicas de Fusão da Mão, do Espólio, das Doutrinas e das Plantas passam pela mesma regra das Fusões possíveis.
