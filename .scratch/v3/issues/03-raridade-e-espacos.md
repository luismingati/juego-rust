# 03: Relíquias raras e lendárias, raridade por desempenho e Espaços por marcos

**What to build:** o catálogo ganha as Relíquias Raras e Lendárias da spec, incluindo a troca Pacto do Avarento. O desempenho da run (rodadas vencidas, vitória e Brasão, quando existir) pesa a raridade das opções do Tributo. Os Espaços de Relíquia passam a crescer com marcos: +1 na primeira vitória e +1 na primeira vitória no Brasão III.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Raras e Lendárias da spec com efeito, cada uma com teste no `Sim`
- [ ] Pesos de raridade no `Balance`; função pura de desempenho → pesos, testada (run curta quase só Comuns; vitória aumenta Raras e Lendárias)
- [ ] `relic_slots(profile)` puro e testado; Conselho mostra os Espaços livres e bloqueados, com a condição de cada um
- [ ] Cartas do Tributo e do Conselho distinguem a raridade visualmente
