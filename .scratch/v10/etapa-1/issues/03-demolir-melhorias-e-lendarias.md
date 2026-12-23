# 03: Demolir Melhorias e Lendárias

**What to build:** o jogador também demole Melhorias, que hoje não têm painel, e Lotes transformados em Lendária. A Lendária que está na Mão fica apagada se um Ingrediente dela for demolido.

**Blocked by:** 02 (Demolir uma construção pelo painel)

**Bloqueio externo:** nenhum

**Área de código:** board, ui (painel e mover), cards (Fusões)

**Status:** done

- [x] Tocar numa Melhoria no Planejamento abre um painel só com "Demolir". Arrastar e Mover continuam só para construções
- [x] Demolir uma Melhoria devolve metade da carta e tira o bônus dela na Batalha seguinte; o acumulado da Arena some, e uma Arena nova começa do zero
- [x] Demolir uma Lendária devolve metade de tudo o que foi pago no Lote, inclusive a carta Lendária, e ela não volta a ser oferecida na run
- [x] Espelhos que copiavam a Melhoria demolida se apagam ou passam a copiar a seguinte, pela regra de hoje
- [x] A Lendária na Mão ou na Reserva só pode ser jogada com todos os Ingredientes presentes, e não só o que é transformado. Faltando um, fica apagada com o motivo; quando ele volta, acende de novo
- [x] Cenários no `Sim` para a Melhoria, a Arena com acumulado, a Lendária que não volta e a Lendária na Mão com cada tipo de Ingrediente do Tabuleiro demolido
- [x] GDD atualizado com essa parte da Demolição

## Notas

- O motivo na carta é "Falta um Ingrediente".
- O GDD entra no lote de documentação do fim da etapa.
