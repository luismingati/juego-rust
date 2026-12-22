# 02: Demolir uma construção pelo painel

**What to build:** no Planejamento, o painel da construção ganha "Demolir", com o ouro que volta. O segundo clique confirma, libera o Lote e devolve metade do que foi pago nele. Traz o registro de ouro pago por Lote e o ponto único por onde toda Demolição vai passar.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** board, ui (painel de ações), economy, cards (jogada), rounds (reinício)

**Status:** ready-for-agent

- [ ] O conteúdo de cada Lote registra o ouro pago de fato nele: carta, níveis e Lendária. Começa em zero, inclusive na construção inicial, e acompanha o conteúdo ao mover, trocar de lugar e expandir o Tabuleiro
- [ ] O custo de Mover e o que veio de graça não entram no registro
- [ ] O conteúdo registra também se já passou por uma Batalha no Tabuleiro; subir o nível no mesmo dia não apaga isso
- [ ] Uma ordem nova do Planejamento demole o Lote, com validação pura que devolve o motivo da recusa: Lote vazio, fora do Tabuleiro ou Aprimoramento, Especialização ou Doutrina pendente naquela construção
- [ ] A devolução é de 50% do registrado, arredondada para baixo, e é um número do `Balance`
- [ ] Existe um ponto único de Demolição, que libera o Lote, devolve o ouro devido (metade, tudo ou nada) e avisa quem reage, dizendo o Lote e se o conteúdo já lutou
- [ ] O estado da run guarda o número de Demolições que contam (só as de conteúdo que já lutou) e zera ao reiniciar
- [ ] O botão mostra o ouro que volta. O primeiro clique troca o texto para a confirmação; fechar o painel, trocar de Lote ou passar o Planejamento desfaz
- [ ] Demolir a última construção é permitido, e a Batalha seguinte funciona sem tropas
- [ ] Cenários no `Sim`: demolir devolve metade da carta e dos níveis e libera o Lote; a construção inicial devolve só metade dos níveis pagos; mover antes de demolir não muda o valor; com escolha pendente, nada muda
- [ ] A demo `demolish` mostra o painel com o ouro que volta e está na lista do `CLAUDE.md`
- [ ] A regra de demolir construção sai da seção 12 e vai para a seção definitiva do GDD; Demolição sai de "Planejado" no `GLOSSARY.md`
