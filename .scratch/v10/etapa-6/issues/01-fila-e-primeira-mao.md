# 01: O Presságio na fila e a primeira Mão que espera

**What to build:** a base de todos os Presságios. O dia 1 pode pedir uma escolha antes da primeira Mão: enquanto ela está pendente não há cartas, e escolher ou recusar distribui a Mão. O escolhido vale até o fim da run. Ainda não há tela, e nenhum Presságio tem efeito: o jogo continua abrindo direto na Mão, e a base é verificada no `Sim`.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** etapa 4, 01 (Fila única de escolhas)

**Encaixe:** Usa a fila de escolhas atual; a Audiência da etapa 4 e a Arca da etapa 5 entram na mesma fila sem travar este ticket.

**Área de código:** rounds, cards, meta, core, bot, debug

**Status:** done

- [x] Existe o catálogo dos oito Presságios, com nome, regra em texto e chave: Febre do ouro, Maré, Primogênitos, Sem volta, Olhos vendados, Segunda vida, Reino pequeno e Tempestade
- [x] O catálogo marca quais já têm efeito, e só esses podem ser oferecidos. Neste ticket nenhum tem, então o dia 1 do jogo não pergunta nada; cada ticket de efeito liga o seu
- [x] O Presságio escolhido fica no estado da run, junto da Casa e das Relíquias, para os sistemas consultarem pelo mesmo caminho
- [x] A escolha do Presságio é a primeira da fila e, pendente, recusa qualquer ordem do Planejamento e o "Batalhar", com a dica própria
- [x] No `Sim`: com três opções pendentes no dia 1 não há Mão; escolher guarda o Presságio e distribui a Mão; recusar distribui a Mão sem Presságio. Pedido de opção inexistente é ignorado
- [x] A primeira Mão é sorteada depois da resposta, já lendo o Presságio escolhido. Nos outros dias a Mão sai na entrada do Planejamento, como hoje
- [ ] Recusar deixa a run igual à de hoje: nada do Presságio consome o sorteio principal da run, e a mesma seed com a gulosa dá o mesmo relatório de antes da mudança (comparar 100 runs)
- [x] O `Sim` tem três começos: o normal, que já recusa o Presságio (os testes atuais continuam sem edição em massa), um que começa com um Presságio dado e um que para na escolha
- [x] A run nova começa sem Presságio, com cenário no `Sim`
- [x] O bot responde à escolha com a recusa em todas as políticas, e conta as cartas oferecidas do dia 1 só depois da resposta
- [x] As demos que começam direto na run recusam o Presságio e continuam funcionando
- [x] GDD e glossário: "Presságio" passa para a forma definitiva, com a regra da escolha e a tabela, que cada ticket de efeito completa

## Notas para quem implementa

- Hoje a Mão é distribuída ao entrar no Planejamento e a entrega do prêmio do Espólio vem logo depois. O prefactor é separar a distribuição da entrada da fase, sem mudar essa ordem nos outros dias.
- O bot anota as cartas oferecidas antes de responder às escolhas. Sem a inversão, a primeira Mão sumiria do relatório.

## Notas

- O sorteio dos Presságios usa um ramo próprio da seed (`GameRng::branch`), então nada dele consome o sorteio principal da run.
- O `Sim` normal recusa sozinho. `new_run_with` começa com um Presságio dado, e `new_run_offering` para na escolha.
- **Recusar é igual a nunca ser perguntado**: nas 12 seeds comparadas, dia a dia, as duas runs saíram idênticas.
- **O relatório de antes e depois não é idêntico**, por isso o critério fica aberto. Em 100 runs da gulosa, antes da etapa foram 42 vitórias e depois 41, com a etapa inteira. Uma parte vem da correção da ordem do prêmio de ouro do Espólio (`d61fa65`), que sozinha já muda runs. Outra já aparece só com os tickets 01 e 02: das 12 seeds, só a 5 mudou, a partir da rodada 12. A causa dessa segunda parte não foi achada; pôr sistemas vazios nos mesmos pontos não muda nada, então não é a ordem dos sistemas. Suspeita não confirmada: o próprio bot, que desde este ticket responde as escolhas pendentes antes de olhar a Mão. O coordenador pediu para parar os experimentos longos.
- GDD e glossário fechados no fim da etapa.
