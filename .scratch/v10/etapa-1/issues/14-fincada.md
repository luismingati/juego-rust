# 14: Fincada

**What to build:** a construção Fincada entra um nível acima, pelo preço normal, e nunca mais sai do Lote. "Mover" e "Demolir" aparecem apagados, com o motivo.

**Blocked by:** 02 (Demolir uma construção pelo painel), 07 (Dourada na construção e na Melhoria)

**Bloqueio externo:** nenhum

**Área de código:** board (níveis, mover, demolir), ui (painel e mover)

**Status:** ready-for-agent

- [ ] Só sai em construções. Num Lote vazio, entra no nível 2 e abre o Aprimoramento; sobre uma de nível 1, vai ao 3 e abre o Aprimoramento e depois a Especialização
- [ ] Uma função pura dá o nível de entrada a partir dos níveis a mais, sem passar do 3; os Alicerces vão usar a mesma
- [ ] Sobre uma construção de nível 2 sem Selo, vai ao 3 e passa o Selo; sobre uma que já tem Selo, vale como carta normal
- [ ] Mover é recusado para a Fincada e para quem tentaria trocar de lugar com ela, com motivo próprio. Os destinos do Mover não destacam o Lote dela
- [ ] Demolir é recusado na validação comum, então vale para qualquer origem da Demolição
- [ ] No painel, "Mover" e "Demolir" aparecem apagados com o motivo; "Subir nível" continua valendo
- [ ] O Lote Fincado transformado em Lendária continua preso
- [ ] O nível a mais não custa nada nem entra no registro de ouro pago
- [ ] Cenários no `Sim` para as entradas nos níveis 2 e 3, as escolhas abertas e as recusas de mover, de ser empurrada e de demolir
- [ ] A Fincada entra no sorteio e aparece no GDD
