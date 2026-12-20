# 08: Arquétipo de Abate

**What to build:** três cartas que fazem cada abate alimentar o próximo.
- **De quem é o abate**: do Esquadrão da tropa que deu o golpe; da Torre que atirou; de ninguém, se veio de um Poder; do Esquadrão da tropa que explodiu, na Morte explosiva.
- **Sede de sangue** (Decreto, Incomum): cada abate dá +4% de cadência ao Esquadrão que matou, até o fim da Batalha, com teto. Vale também para Torres.
- **Troféus** (Melhoria em Linha, Incomum): abates das construções na área contam em dobro para os efeitos de abate e para o ouro.
- **Golpe de misericórdia** (Decreto, Raro): o dano que sobra de um abate passa para o inimigo mais próximo do morto, e pode encadear.
- As três cartas levam a marca de Abate.
- A Ficha da construção mostra a cadência acumulada da Sede de sangue durante a Batalha e o efeito dos Troféus, com a origem.

**Blocked by:** 07 (Arquétipo no sorteio)

**Status:** ready-for-agent

- [ ] Autoria do abate em função pura testada, incluindo Torre, Poder e explosão da Morte explosiva
- [ ] Poderes e Morte explosiva passam a registrar autoria (hoje o abate fica com quem bateu por último); a explosão leva a construção de origem da tropa que explodiu
- [ ] O relatório da Batalha usa a mesma autoria
- [ ] Ouro por abate numa regra única, consultada pelos sistemas que hoje pagam separados (base, Tesouraria, bônus de abate e Aprimoramento do Mercado)
- [ ] Sede de sangue: acúmulo por Esquadrão, zerado no fim da Batalha; bônus e teto no `Balance`
- [ ] Troféus: abate em dobro para Sede de sangue e para o ouro (base, Tesouraria, Flechas de caça e Espólio de guerra)
- [ ] Golpe de misericórdia: dano excedente em função pura testada; encadeamento dentro do teto de reações por quadro
- [ ] Testes no `Sim`: com Sede de sangue, o Esquadrão ataca mais rápido depois de abater e volta ao normal na Batalha seguinte; com Troféus, o mesmo abate rende o dobro de ouro e de acúmulo; com Golpe de misericórdia, um golpe grande mata dois inimigos fracos
- [ ] Teste no `Sim`: a explosão da Morte explosiva dá o abate ao Esquadrão da tropa que explodiu
- [ ] Teste no `Sim`: numa Onda Miserável, os Troféus não geram ouro
- [ ] Cartas no catálogo com preço, raridade, texto e marca de Abate
- [ ] Ficha recebe o acumulado da Batalha e mostra os efeitos novos com a origem
- [ ] GDD (catálogo) atualizado
