# 06: Quartel e treino

Spec: [MVP jogável](../spec.md)

**What to build:** O jogador constrói o quartel e treina guerreiros; o castelo treina peões. Cada construção de treino tem uma fila com tempo de treino; o ouro é pago ao enfileirar e devolvido ao cancelar. Treinar exige espaço de população; se uma casa cair e a população passar do limite, ninguém morre, só o treino fica bloqueado. Clique direito com a construção selecionada define o ponto de encontro; sem ele, a unidade nova fica ao lado da construção. A barra de comando mostra os botões de treino com custo e a fila.

**Blocked by:** 05

**Status:** ready-for-agent

- [ ] Teste de simulação: enfileirar desconta ouro; cancelar devolve; após o tempo de treino a unidade surge.
- [ ] Teste de simulação: sem espaço de população o treino é recusado.
- [ ] Teste de simulação: unidade nova vai ao ponto de encontro definido.
- [ ] Teste de simulação: com a população acima do limite, ninguém morre e o treino fica bloqueado.
- [ ] No jogo, a barra de comando mostra a fila e o progresso do treino.
