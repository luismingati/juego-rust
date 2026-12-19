# 08: Raridade Lendária e a primeira Fusão (Legião dos Mártires)

**What to build:** o caminho completo de uma Fusão, com a Legião dos Mártires. Com um Cemitério no Tabuleiro e o Decreto Morte explosiva ativo, a próxima Mão traz a Lendária garantida como 4ª carta, revelada por último com suspense: tremor da carta, feixe roxo e tremor de câmera.
- Trocar a Mão mantém a Lendária.
- Se a Batalha começar sem ela ser jogada, ela sai da Mão e passa a ter chance alta de voltar em cada Mão seguinte, enquanto a receita continuar completa.
- Ela custa mais que uma Rara e só pode ser jogada sobre um Cemitério. Jogada, transforma o Cemitério: as tropas no Anel passam a voltar até 3 vezes por Batalha.
- Cada Lendária sai no máximo uma vez por run.
- A Lendária nunca sai no sorteio normal de raridade nem mexe no contador de azar (ADR 0001).

**Blocked by:** 01 (Revelação da Mão)

**Status:** ready-for-agent

- [ ] `Rarity` ganha Lendária, fora do sorteio de raridade e do contador de azar; testes de participação por raridade continuam valendo
- [ ] Tabela de Fusões (Lendária, Ingredientes, Ingrediente transformado), já com as 5 receitas
- [ ] Função pura das receitas completas e das que estão a exatamente 1 Ingrediente; construção como Ingrediente exige nível 3 e, se tiver Especialização, qualquer uma; testes
- [ ] Estado da run por Fusão (oferecida, jogada)
- [ ] Função pura da oferta: garantida na primeira Mão depois de completar, chance do `Balance` depois disso, no máximo uma por Mão, nunca depois de jogada; testes
- [ ] A Lendária entra como carta extra na Mão e é preservada na troca de Mão
- [ ] Preço da Lendária no `Balance`, acima da Rara
- [ ] Carta Legião dos Mártires (Melhoria Lendária) jogável só sobre um Lote com Cemitério; os Lotes válidos ficam destacados
- [ ] Teste no `Sim`: completar a receita faz a próxima Mão ter 4 cartas, sendo uma a Lendária
- [ ] Teste no `Sim`: trocar a Mão mantém a Lendária, começar a Batalha a retira, e depois de jogada ela nunca mais aparece na run
- [ ] Teste no `Sim`: depois da Legião, uma tropa no Anel volta mais de uma vez na mesma Batalha
- [ ] Teste no `Sim`: a Lendária é recusada num Lote sem Cemitério
- [ ] Visual roxo da Lendária (brilho da carta, igual às Relíquias Lendárias) e suspense da revelação
- [ ] O Cemitério transformado fica diferenciado no Tabuleiro e na Ficha
- [ ] Demo `legendary` (Mão com a Lendária revelada)
