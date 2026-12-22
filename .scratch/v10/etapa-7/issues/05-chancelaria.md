# 05: Chancelaria

**What to build:** no Reinado, quem tem a Corte ampliada pode pagar por uma escolha de 1 Decreto entre 3, na hora, uma vez por dia.

**Blocked by:** 03 (Ameias e as Obras que abrem no Reinado)

**Bloqueio externo:** nenhum

**Área de código:** buildings, cards (escolha de Decreto), ui, rounds

**Status:** ready-for-agent

- [ ] Chancelaria abre com a Corte ampliada, custa 600, ×1,5 a cada compra, sem limite na run e com limite de uma por dia
- [ ] Comprar abre a tela de escolha de Decreto que já existe, com um título próprio, sem dizer que o prêmio veio de elite ou Chefe
- [ ] Os três Decretos saem do mesmo sorteio da escolha pós-elite, que nunca traz Decreto de Facção quando eles existirem
- [ ] A escolha trava qualquer ordem do Planejamento até a resposta; depois, o Planejamento continua de onde estava
- [ ] A segunda compra do dia é recusada com o motivo no painel, e volta a ser possível no dia seguinte
- [ ] Com outra escolha de recompensa pendente, a compra é recusada sem cobrar
- [ ] Cenários no `Sim`: abre três Decretos e ativa o escolhido; recusa a segunda compra do dia; libera no dia seguinte; recusa sem a Corte ampliada
- [ ] As demos `works` e `reign-works` mostram Chancelaria ao lado da Corte ampliada
- [ ] GDD: a linha e as regras de Chancelaria em "Obras do Castelo"; a frase da Provação Sem lei fica com a etapa 8
