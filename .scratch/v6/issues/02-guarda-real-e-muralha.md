# 02: Guarda real e Muralha de escudos viram redução de dano

**What to build:** a Guarda real (Especialização do Quartel) e a Muralha de escudos (Aprimoramento do Quartel) deixam de usar o Peso. Com a Guarda real, os guerreiros recebem 35% menos dano de qualquer fonte. Com a Muralha de escudos, recebem 50% menos dano de arqueiros. Os textos das cartas e das Fichas descrevem o novo efeito. Isso tira essas duas escolhas do Peso antes de ele ser apagado no ticket 04.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Redução de dano por tipo de atacante, aplicada ao receber o golpe, em função pura testada (as duas reduções se multiplicam quando ambas valem)
- [ ] Guarda real: 35% menos dano recebido pelos guerreiros do Quartel que a escolheu; números no `Balance`
- [ ] Muralha de escudos: 50% menos dano de arqueiros para os guerreiros do Quartel que a escolheu; números no `Balance`
- [ ] Textos da Especialização e do Aprimoramento atualizados, sem citar Peso
- [ ] Testes no `Sim`: um guerreiro com Guarda real perde 35% menos vida que um comum sob o mesmo ataque; com Muralha de escudos, perde metade sob flechas e o mesmo que um comum sob golpes corpo a corpo
- [ ] Guarda real e Muralha de escudos não alteram mais o Peso
