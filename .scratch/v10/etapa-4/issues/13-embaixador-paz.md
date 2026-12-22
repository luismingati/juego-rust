# 13: O Embaixador: Paz

**What to build:** o jogador tira uma Facção da run. Ela não aparece mais no Espólio, que passa a ter duas opções: a sem Traço e a de mais Traços.

**Blocked by:** 11 (Escolha do alvo, com o Esquadrão do Desertor)

**Bloqueio externo:** nenhum

**Área de código:** rounds (escolha do inimigo), ui (Espólio)

**Status:** ready-for-agent

- [ ] O alvo é uma Facção entre Vermelha, Amarela e Roxa, em cartas com o nome e as cores dela
- [ ] A relação de cada Facção com o jogador (normal, Paz e, depois, Guerra) fica no registro da run e zera na run nova
- [ ] O Espólio passa a trazer duas opções: a sem Traço e a de mais Traços daquele dia, sorteadas entre as Facções que sobraram
- [ ] A Onda do dia, já escolhida, não muda, mesmo que seja da Facção em Paz
- [ ] Elites, Chefes e revanches não mudam. Cartas daquela Facção que o jogador já tem continuam valendo
- [ ] A Paz não cabe se já houver uma Facção em Paz, o que só acontece quando a lista de visitantes recomeça
- [ ] A tela atual do Espólio e o bot funcionam com duas opções
- [ ] Cenário no `Sim`: com a Paz, 5 Espólios seguidos trazem duas opções, nenhuma da Facção escolhida, uma sem Traço e a outra com o máximo do dia
- [ ] GDD: a Paz vai para a tabela definitiva
