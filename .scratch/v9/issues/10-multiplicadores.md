# 10: Multiplicadores

**What to build:** os atributos de uma construção passam a ser calculados em duas camadas: a soma dos bônus e, depois, os multiplicadores, que multiplicam entre si e não têm teto (ADR 0002). Entrega as duas cartas que multiplicam: Arsenal (Melhoria, Cruz: ×1,5 no dano) e Grande obra (Decreto: os bônus de todas as Melhorias valem ×1,5).

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] O cálculo de atributos tem uma camada de soma e uma de multiplicação, aplicada depois; sem multiplicador, nenhum número do jogo muda
- [ ] Arsenal multiplica o dano das construções na Cruz; dois Arsenais sobre o mesmo Lote multiplicam entre si
- [ ] Grande obra multiplica a parte da soma que vem de Melhorias, nos atributos percentuais; não mexe em contagens inteiras nem em outros multiplicadores; cópias do Decreto multiplicam entre si
- [ ] Nenhuma das duas tem teto de valor
- [ ] As duas cartas são Raras, com preço de primeira estimativa no balanceamento, e entram no sorteio da Mão; a Grande obra entra também nas escolhas de Decreto
- [ ] A Ficha mostra os multiplicadores separados dos bônus somados, com a origem de cada um, e destaca os Lotes de origem
- [ ] A Ficha do Arsenal mostra formato, efeito e quantas construções afeta, como as outras Melhorias
- [ ] Cenários no `Sim`: dois Arsenais sobre um Quartel; Arsenal com Forja (soma antes, multiplica depois); Grande obra com Forja
- [ ] Testes puros da conta de soma e multiplicação
- [ ] Demo de captura da Ficha em duas camadas; lista de demos do `CLAUDE.md` atualizada
- [ ] GDD atualizado: a ordem da conta e as duas cartas no catálogo
