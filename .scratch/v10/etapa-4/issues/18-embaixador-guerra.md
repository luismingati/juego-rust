# 18: O Embaixador: Guerra

**What to build:** o jogador declara guerra a uma Facção. Ela vem sempre com 1 Traço a mais, e vencê-la sempre dá uma carta do conjunto dela.

**Blocked by:** 03 (A Onda do dia pode mudar no Planejamento); 13 (O Embaixador: Paz)

**Bloqueio externo:** etapa 3, 01 (Entrega da carta de Facção, com a Pensão); etapa 3, 04 (O conjunto da Facção na carta do Espólio)

**Encaixe:** etapa 3: a entrega da carta de Facção depois de eliminar a Onda, com a chance decidida pelos Traços da opção; e a Tela do Espólio nova, com uma carta grande por Facção

**Área de código:** rounds (escolha do inimigo), cards (cartas de Facção), ui (Espólio), debug

**Status:** done

- [x] O alvo é uma Facção que não está em Paz nem em Guerra; sem nenhuma, o Pacto não cabe
- [x] A opção daquela Facção no Espólio ganha 1 Traço, dentro do limite de 5 com os permanentes; sem Traço livre, ele não entra naquele dia
- [x] O Traço a mais conta para o prêmio e para a chance da carta, e três Traços valem como dois
- [x] Eliminar a Onda dela garante a carta do conjunto, mesmo no dia em que o Traço não entrou; Vazamento continua sem dar carta, e sem carta útil a Mão vem normal
- [x] Vale do próximo Espólio em diante; a Onda do dia não muda
- [x] Com a tela nova, a carta da Facção leva a faixa "Guerra: +1 Traço" e mostra a chance como certeza; com a Paz, as duas cartas ficam centralizadas
- [x] Cenários no `Sim`: Traço a mais e carta garantida; prêmio de dois Traços na opção com três; sem Traço livre, com 3 permanentes
- [x] Demo `war` (Espólio com a faixa) entra na lista do `CLAUDE.md`, e a `audience` passa a mostrar os dois Pactos de texto mais longo, para conferir que cabem na tela
- [ ] GDD: a Guerra vai para a tabela definitiva, com a regra na parte das cartas de Facção

## Notas

- O Traço da Guerra só entra se nenhum Traço dele já for permanente ou de outra opção do mesmo Espólio. Sem Traço livre, a faixa diz só "Guerra", e a carta continua garantida.
- A Guerra fica guardada na opção escolhida, por isso a Onda do dia em que o Pacto é aceito não muda nem ganha a garantia.
- A Paz também não aceita uma Facção em Guerra.
- As 2 Raras do Mercador entram depois da carta de Facção e nunca a substituem.
- A demo `audience` sorteia todos os Pactos que cabem e mostra os dois de texto mais longo, mesmo de visitantes diferentes.
- O GDD e o glossário entram na passada de documentos do fim da etapa.
