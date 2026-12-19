# 05: Papéis e Sitiantes

**What to build:** todo inimigo passa a ter um Papel: comum ou Sitiante (o Corredor vem no ticket 06). O Papel é sorteado na geração da Onda pela proporção da Facção: Vermelha só comuns, Roxa com cerca de 30% de Sitiantes e Preta com cerca de 15%. O chefe é sempre Sitiante. O Sitiante prioriza torres e construções antes de tropas e reaproveita o comportamento de abrir caminho que hoje só o chefe tem. As torres passam a atirar primeiro nos Sitiantes e depois no inimigo mais próximo. Na geração da Onda, o que o código chama de "group" passa a se chamar Investida.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] "group" renomeado para Investida na geração da Onda e onde mais aparecer (identificadores em inglês: por exemplo `Assault`), sem mudar comportamento
- [x] Papel como componente do inimigo; proporções por Facção no `Balance`
- [x] Função pura de sorteio de Papel, com testes: Vermelha só comuns, Roxa e Preta com Sitiantes na proporção aproximada, chefe sempre Sitiante
- [x] Teste no `Sim`: um Sitiante perto de uma torre e de uma tropa ataca a torre primeiro
- [x] Teste no `Sim`: um Sitiante bloqueado abre caminho quebrando construção, como o chefe faz hoje
- [x] Função pura de prioridade de alvo da torre, com testes: Sitiante antes do mais próximo; deixar um ponto de extensão para o Corredor do ticket 06
- [x] Os testes atuais do chefe e da prioridade tropa/torre/castelo continuam passando
