# 11: Manutenção, Fome e resumo da rodada

Spec: [MVP jogável](../spec.md)

**What to build:** No fim de cada rodada, com o jogo pausado, cada unidade come 1 de carne, peões primeiro e depois tropas mais antigas. Quem não comer entra em Fome na rodada seguinte: −25% de dano e sem cura no início da Preparação. Ninguém morre de fome. Depois aparece por 3 s o resumo da rodada (abatidos, ouro ganho, dano no castelo, carne gasta, unidades com Fome). Entre rodadas, árvores voltam a crescer depois do número de rodadas do balanceamento e novas ovelhas aparecem no pasto até o limite.

**Blocked by:** 04, 09

**Status:** ready-for-agent

- [ ] Teste unitário: ordem de alimentação com carne insuficiente.
- [ ] Teste de simulação: unidade sem carne entra em Fome, causa menos dano e não é curada na Preparação seguinte.
- [ ] Teste de simulação: a Fome dura só uma rodada.
- [ ] Teste de simulação: toco volta a ser árvore após as rodadas definidas; ovelhas renascem até o limite.
- [ ] No jogo, o resumo aparece por 3 s com os números da rodada.
