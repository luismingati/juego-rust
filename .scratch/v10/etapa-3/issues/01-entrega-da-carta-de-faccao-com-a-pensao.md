# 01: Entrega da carta de Facção, com a Pensão

**What to build:** vencer uma Onda escolhida no Espólio pode trazer, na Mão seguinte, uma carta que só existe no conjunto daquela Facção. A primeira é a Pensão, da Amarela: a cada 5 tropas mortas na Batalha, +1 de ouro no Espólio. Os outros conjuntos começam vazios e recebem as cartas nos tickets seguintes, sem mudar a entrega.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** etapa 1, 01 (Carta com Selo opcional na Mão e na Reserva)

**Encaixe:** Conflito provável com a etapa 1, na troca do que a Mão e a Reserva guardam (carta com Selo): quem chegar depois adapta. O Selo na carta de Facção fica no ticket 13.

**Área de código:** cards, rounds, economy

**Status:** done

- [x] O catálogo marca a Facção de cada carta e a ordem de cada conjunto. Carta marcada nunca sai na Mão normal, na troca de Mão, no prêmio de Rara, no Decreto de prêmio do Espólio, nas escolhas de Decreto depois da elite e do Chefe nem no Decreto aleatório que vem de Relíquia. A Cópia régia pode copiar uma já ativa
- [x] Função pura da chance pelos Traços da opção, sem contar os permanentes: 1 em 4 sem Traço, 1 em 2 com um, certeza com dois ou mais; os números ficam no `Balance`
- [x] A chance é decidida quando a Batalha termina, com a opção que estava em jogo e o resultado dela. Onda eliminada conta, inclusive quando a Exaustão derruba os dois lados; Vazamento, o dia 1 e as Ondas da Facção Preta não dão carta. Escolher o próximo inimigo no Espólio não muda a Facção premiada
- [x] No Planejamento seguinte, a carta troca de lugar com uma carta comum da Mão, sem aumentar o total, depois da Lendária e do prêmio de Rara. Nunca ocupa o lugar da Lendária nem o da Rara garantida pelo prêmio do Espólio. Se a Mão já trazia uma Rara e o prêmio não trocou nada, uma Rara fica
- [x] O sorteio é só entre as cartas úteis do conjunto naquele Planejamento, com o peso dobrado de Arquétipo, sem Raridade e sem mexer no contador de azar. Sem carta útil, a Mão vem normal
- [x] O estado da run guarda, por Facção, o que já foi oferecido. Uma carta só volta depois que todas as úteis saírem, também no Reinado, e o registro zera na run nova. O ciclo é uma função pura, testada com conjuntos de vários tamanhos
- [x] A carta some na troca de Mão, pode ir para a Reserva e continua lá na rodada seguinte
- [x] Pensão: Comum, 35, Arquétipo de Morte. Conta as mortes de tropas da Batalha, inclusive a que voltou e morreu de novo; a morte por Exaustão não conta. Paga numa linha própria do ouro do dia, que entra no total e na Façanha de ouro. Onda Miserável não corta, e cada cópia paga de novo
- [x] O prêmio de Rara e o ciclo do conjunto não quebram quando a Facção tem o conjunto vazio
- [x] Cenários no `Sim`: vencer uma opção Amarela com dois Traços sempre traz a Pensão na Mão seguinte; com Vazamento, nenhuma; a Lendária e a Rara garantida ficam; a troca de Mão tira a carta; a Reserva guarda; 10 mortes pagam 2 de ouro, e as mortes por Exaustão não pagam
- [x] GDD: a regra dos conjuntos e a Pensão vão para as seções definitivas. Glossário: "Carta de Facção" e "Conjunto da Facção" saem de "Planejado"

## Notas

- A carta de Facção entra no último lugar da Mão que não é Lendária nem a única Rara garantida pelo prêmio.
- Quando a última carta útil do conjunto sai, o registro daquela Facção zera na hora, então nenhuma fica marcada como já saída.
- Relíquia e escolhas de Decreto sorteiam de `Decree::drawable`, que deixa de fora os Decretos de Facção.
- GDD e glossário ficam para o fechamento da etapa.
