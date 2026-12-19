# 02: Formação da Linha de frente

**What to build:** as tropas aliadas formam uma parede. A Linha de frente fica na Linha de reunião numa linha vertical, com espaçamento fixo, centralizada na altura do grupo inimigo que se aproxima e deslizando conforme ele se move. Guerreiros ficam na primeira fileira e lanceiros logo atrás, atacando por cima graças ao alcance maior. Sem guerreiros, os lanceiros sobem para a primeira fileira. Quem morre é substituído por quem está atrás na mesma altura; sem reservas, a linha se aperta para o centro. No choque, cada unidade bate em quem está em contato com ela, sem trocar de alvo atravessando a briga.

**Blocked by:** 01 (Choque de linhas por Peso)

**Status:** ready-for-agent

- [ ] Função pura que monta as vagas da formação a partir das unidades, da altura da ameaça e da posição da linha, com testes: guerreiros na frente, lanceiros atrás, lanceiros sobem sem guerreiros, aperto para o centro com poucas unidades, sobras identificadas para o contorno do ticket 07
- [ ] Teste no `Sim`: a Linha de frente forma uma linha vertical na Linha de reunião, guerreiros à frente dos lanceiros
- [ ] Teste no `Sim`: a linha acompanha a altura de um inimigo que se aproxima por cima ou por baixo
- [ ] Teste no `Sim`: quando um guerreiro da frente morre, quem está atrás fecha o buraco
- [ ] Lanceiros na segunda fileira causam dano no inimigo em contato com a primeira
- [ ] Quem está em contato com um inimigo não troca de alvo; a escolha por distância e ameaça ao castelo vale só para quem ainda não está no choque
- [ ] Testes antigos que fixam o alvo mais próximo no campo todo são atualizados para a nova regra
- [ ] Captura de uma Batalha mostrando a parede formada
