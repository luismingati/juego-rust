# 01: Fila única de escolhas

**What to build:** prefactor. Hoje a ordem das escolhas está escrita em mais de um lugar: na regra, na tela e na recusa do Decreto enquanto há Traço. Ela passa a ter uma definição só, usada pela regra, pela tela, pela dica da Mão e pelo bot. O jogo se comporta como hoje, e a dica passa a dizer o que a escolha pendente bloqueia. Incluir uma escolha nova vira pôr um item na lista.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** rounds, ui, cards (escolha de Decreto), board (telas das escolhas), bot

**Status:** done

- [x] Uma lista única define a ordem (hoje: Traço permanente, Decreto, Aprimoramento, Especialização, Doutrina) e, para cada escolha, se trava qualquer ordem do Planejamento ou só o "Batalhar"
- [x] A tela, a dica da Mão, a recusa de ordens, o "Batalhar" e o bot leem essa lista; nenhum deles repete a ordem
- [x] Responder a uma escolha que não é a da vez é recusado, sem uma escolha precisar conhecer as outras
- [x] Com Traço ou Decreto pendente, a dica diz que nada mais pode ser feito antes da resposta; com uma escolha de construção, diz que só o "Batalhar" espera
- [x] Teste puro: com tudo pendente ao mesmo tempo, as escolhas saem uma a uma, na ordem fixa
- [x] Cenário no `Sim`: com Decreto e Aprimoramento pendentes, jogar carta é recusado até o Decreto; depois dele, jogar é aceito e só o "Batalhar" espera
- [x] Os testes atuais da escolha de Traço, de Decreto e das três da construção continuam passando
- [x] GDD: a ordem e o que cada escolha trava, na parte que já existe no jogo, vão para a seção definitiva; as que faltam (Presságio, Audiência e Arca) continuam como planejadas

## Notas

- A lista é `PendingDecision::QUEUE`, em `src/rounds/decisions.rs`: cada item diz a escolha e o que ela segura (`Hold::Planning` ou `Hold::Battle`). Para incluir uma escolha: a variante, a linha na lista, o texto da dica e quem diz que ela está pendente. A regra liga o sistema que responde com `its_turn(PendingDecision::X).pipe(sistema)`.
- O GDD entra na passada de documentos do fim da etapa.
