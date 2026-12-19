# 02: Tela de escolha genérica com revelação

**What to build:** refatoração preparatória. A tela de Especialização vira uma tela de escolha genérica, que recebe título, rótulo da fita e 2 ou 3 opções quaisquer, e cujas opções desviram uma a uma com a mesma pose da revelação da Mão. Para o jogador, a Especialização continua igual, só que animada. A tela fica pronta para receber o Aprimoramento (05) e a 3ª Especialização (07).

**Blocked by:** 01 (Revelação da Mão)

**Status:** ready-for-agent

- [ ] A tela aceita título, rótulo e uma lista de 2 ou 3 opções (nome, texto, arte), sem saber se é Aprimoramento ou Especialização
- [ ] As opções desviram uma a uma a partir do instante em que a tela abre; opção virada não aceita clique
- [ ] A Especialização atual passa a usar a tela genérica, com o mesmo comportamento (bloqueia a Batalha até escolher)
- [ ] Testes atuais da tela de Especialização continuam passando ou são atualizados
- [ ] A demo `specialize` continua funcionando, capturando com a revelação terminada
