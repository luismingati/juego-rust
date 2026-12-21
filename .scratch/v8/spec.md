# Spec v8: Reinado (continuar depois da Vitória, Chefes, níveis sem limite e Obras)

**Status:** ready-for-agent

## Problem Statement

A run termina quando começa a ficar boa.

- **Não há para onde ir depois do chefe.** A Vitória na rodada 15 encerra a run, e o jogador que montou uma build forte não descobre até onde ela aguenta.
- **O perigo some no fim.** No relatório do bot (`.scratch/v7/depois-v7.txt`, gulosa), de 31% a 45% das runs que chegam às rodadas 7 a 10 morrem nelas; nas rodadas 11 a 14 são de 6% a 11%.
- **O reino para de crescer.** O Tabuleiro vai até 5×5, as construções até o nível 3, que dá só +30% de vida e dano, e as tropas até 80 vivas. O ouro passa a sobrar.
- **O fim é sempre igual.** O chefe é sempre o mesmo lanceiro, sem regra própria.
- **O chefe pode ser pulado.** Se as tropas caem na rodada 15 e o castelo aguenta, a run segue para a rodada 16 sem chefe, e vencer essa Onda conta como vitória.
- **Algumas Batalhas não acabam.** O bot achou lutas travadas em que só sobram monges ou em que a cura supera o dano.

## Solution

1. **Reinado**: derrotar o Chefe da rodada 15 grava a Vitória na hora e oferece "Encerrar" ou "Continuar reinando". Quem continua enfrenta Ondas cada vez mais fortes até o castelo cair. O recorde fica no Perfil.
2. **Chefes**: quatro, cada um com regra própria, nas rodadas 15, 20, 25 e assim por diante. O que sobrevive volta ferido na rodada seguinte.
3. **Traço permanente e Decreto**: cada Chefe derrotado dá um Decreto à escolha e cobra um Traço que passa a valer em todas as Ondas.
4. **Níveis sem limite**: do 4 em diante, pagos direto com ouro, sem carta.
5. **Obras**: quatro melhorias do Castelo compradas com ouro.
6. **Exaustão**: toda Batalha termina.
7. **"Dia" na tela**: a rodada aparece para o jogador como "Dia". Código, specs e glossário continuam com Rodada.

## User Stories

### Dia

1. Como jogador, quero ver "Dia 12" no lugar de "Rodada 12/15", para a run contar a história de um reino que resiste.
2. Como jogador, quero que toda tela, carta, Relíquia e marco use "dia" do mesmo jeito, para não ver dois nomes para a mesma coisa.
3. Como desenvolvedor, quero que o código continue com `round`, para a mudança ser só de texto.

### Vitória e Reinado

4. Como jogador, quero que derrotar o Chefe da rodada 15 grave a Vitória e o Brasão na hora, para nada do que venha depois tirar isso de mim.
5. Como jogador, quero escolher entre "Encerrar" e "Continuar reinando" na tela de Vitória, para testar minha build se eu quiser.
6. Como jogador que continua, quero receber o Espólio do dia do Chefe, para começar o Reinado com o ouro que ganhei.
7. Como jogador, quero que a dificuldade do Reinado acelere, para a run sempre ter um fim.
8. Como jogador, quero que o dia seguinte à morte de um Chefe seja de respiro, para reorganizar o reino.
9. Como jogador, quero escolher a Facção nos outros dias do Reinado, como antes, para continuar decidindo o risco.
10. Como jogador, quero encerrar o Reinado pela Pausa a qualquer momento e receber o Tributo, para parar sem ter que perder.
11. Como jogador, quero um único Tributo por run, no fim de verdade, com mais chance de Relíquia rara a cada dia do Reinado, para continuar valer a pena.
12. Como jogador, quero ver o recorde "Dia 37" no Conselho e na tela final, para ter uma marca a bater.
13. Como jogador que cai no Reinado, quero uma tela final que mostre que venci e até que dia reinei, para a queda não parecer derrota.
14. Como jogador, quero que uma run conte uma vez só nas estatísticas do Perfil, mesmo com Vitória e queda.

### Chefes

15. Como jogador, quero um Chefe sorteado entre quatro na rodada 15 e a cada 5 rodadas do Reinado, para o fim da run variar.
16. Como jogador, quero que um Chefe nunca seja o mesmo que o anterior.
17. Como jogador, quero saber 3 dias antes qual é o Chefe e a regra dele, para me preparar.
18. Como jogador, quero reconhecer o Chefe pela cor e pelo tamanho, para achá-lo no meio da luta.
19. Como jogador, quero enfrentar O Conquistador (lanceiro), que com metade da vida bate e anda mais rápido, para ter que acabar com ele depressa.
20. Como jogador, quero enfrentar O Guardião (guerreiro), que recebe metade do dano com escolta por perto, para ter que limpar a escolta antes.
21. Como jogador, quero enfrentar A Caçadora (arqueiro), com flechas que explodem e miram a Retaguarda, para ter que proteger arqueiros e monges.
22. Como jogador, quero enfrentar O Profeta (monge), que chama reforços até cair, para ter que alcançá-lo.
23. Como jogador, quero que matar o Chefe encerre a Batalha na hora, com a escolta fugindo, para o golpe final ser o pico.
24. Como jogador, quero que os que fogem e os reforços do Profeta não paguem ouro, para deixar o Chefe vivo nunca ser lucro.

### Revanche

25. Como jogador, quero que o Chefe que sobreviveu volte na rodada seguinte com a vida que sobrou, junto da Onda daquele dia, para o dano que causei contar.
26. Como jogador, quero ver na prévia que o Chefe volta e com quanta vida.
27. Como jogador, quero que a Vitória possa sair na rodada 16 ou depois, se for quando o primeiro Chefe cair.
28. Como jogador, quero que nunca haja dois Chefes juntos.

### Traço permanente e Decreto

29. Como jogador que segue reinando, quero escolher 1 entre 2 Traços para valerem em todas as Ondas seguintes, para escolher o veneno que minha build aguenta.
30. Como jogador, quero no máximo 3 Traços permanentes.
31. Como jogador, quero ver os Traços permanentes fixos no topo da tela.
32. Como jogador, quero que o Espólio não ofereça um Traço que já é permanente.
33. Como jogador, quero escolher 1 entre 3 Decretos depois de cada Chefe, como nas elites, para o Reinado ter prêmio além do ouro.
34. Como jogador, quero que as duas escolhas bloqueiem o Planejamento até serem feitas, para não perdê-las.

### Níveis sem limite

35. Como jogador, quero clicar numa construção de nível 3 ou mais e pagar para subir o nível, para gastar ouro sem depender da Mão.
36. Como jogador, quero ver o preço e o ganho antes de pagar.
37. Como jogador, quero que os níveis 1 a 3 continuem por carta, para a Mão continuar importando.
38. Como jogador, quero que o nível alto do Mercado dê mais renda e o do Monastério mais cura.
39. Como jogador, quero ver o nível na construção e na Ficha, qualquer que seja o número.
40. Como jogador, quero que o clique numa construção abra um painel com "Mover" e "Subir nível", para as duas ações caberem no mesmo gesto.
41. Como jogador, quero que uma construção transformada por Lendária também suba de nível e mantenha o efeito.

### Obras

42. Como jogador, quero clicar no Castelo no Planejamento e ver as Obras, com efeito e preço.
43. Como jogador, quero as Muralhas reforçadas, que aumentam a vida máxima do castelo e curam o mesmo tanto.
44. Como jogador, quero o Torreão, que faz o castelo atirar e causa mais dano a cada compra.
45. Como jogador, quero a Segunda Reserva, para guardar 2 cartas.
46. Como jogador, quero a Corte ampliada, para receber 1 carta a mais na Mão.
47. Como jogador, quero as Obras disponíveis desde a rodada 1, para guardar para elas ser um plano da run inteira.
48. Como jogador, quero que uma Obra única já comprada apareça como concluída.

### Fim garantido e desempenho

49. Como jogador, quero que uma Batalha longa demais entre em Exaustão, para nunca ficar preso numa luta que não acaba.
50. Como jogador, quero um aviso na tela quando a Exaustão começa, para entender por que todos perdem vida.
51. Como jogador, quero no máximo 250 inimigos na Onda, com o excesso virando vida e dano, para o jogo continuar fluido.

### Placeholders e bot

52. Como desenvolvedor, quero que o tipo de inimigo seja separado do sprite que ele usa, para trocar a arte depois sem mexer em regra.
53. Como desenvolvedor, quero que o bot troque a Mão, compre níveis e Obras e jogue o Reinado, para balancear com números.
54. Como desenvolvedor, quero que o relatório mostre até que rodada o Reinado chega, para ajustar a curva.

## Implementation Decisions

- **Dia**
  - Só muda o texto mostrado. Marcos, Relíquias, prévia, Espólio, Conselho e telas finais entram na troca.
  - O topo mostra "Dia N" antes e depois da Vitória. A meta da rodada 15 aparece pelo anúncio do Chefe.
- **Fim da run**
  - Hoje a fase de Vitória grava o Perfil, entrega o Tributo e é final, e a de Derrota faz o mesmo. Se a run continuar, a queda gravaria tudo de novo.
  - A Vitória passa a ser um marco: grava uma vez o número de vitórias, o Brasão e os marcos de Casa. O fim da run grava uma vez as runs jogadas e o recorde, e entrega o Tributo. O fim acontece ao Encerrar na tela de Vitória, ao Encerrar pela Pausa ou quando o castelo cai.
  - O desempenho do Tributo usa a vitória obtida, mesmo com queda depois, e todas as rodadas vencidas.
  - O recorde usa o maior dia alcançado que o Perfil já guarda. Perfis antigos continuam válidos.
  - Fechar o jogo durante o Reinado mantém a Vitória e perde o recorde e o Tributo daquela run.
- **Sequência ao derrotar o Chefe**
  - Primeira vez: golpe final → tela de Vitória → se continuar, Espólio com ouro e escolha de Facção → escolha do Traço permanente → escolha do Decreto → Planejamento.
  - Nas seguintes, igual, sem a tela de Vitória.
  - As duas escolhas usam a tela de escolha genérica com revelação e bloqueiam o Planejamento pelo mesmo caminho da escolha pós-elite. Aprimoramento e Especialização pendentes vêm depois. Uma escolha fora da vez é recusada: a ordem é Traço, Decreto, Aprimoramento, Especialização.
- **Calendário**
  - Uma função pura diz o que é cada rodada, a partir da rodada, do Chefe vivo e da rodada em que o último caiu.
  - Até a 14, nada muda: elites em 5 e 10, respiros em 6 e 11, alívio na 14.
  - O primeiro Chefe vem na 15. Cada próximo vem no primeiro múltiplo de 5 que esteja a pelo menos 3 rodadas da queda do anterior: caiu na 17, vem na 20; caiu na 18 ou 19, vem na 25. Assim sempre há respiro e tempo de aviso.
  - A rodada seguinte à morte de um Chefe é de respiro. Não há elites no Reinado.
  - O Chefe é sorteado quando passa a ser anunciado, 3 rodadas antes, e não muda mais. Se o próximo vem exatamente 3 rodadas depois da queda, o anúncio sai na rodada seguinte a ela. Mesma seed, mesmo Chefe.
- **Revanche**
  - A vida que sobrou é guardada em valor absoluto quando a Batalha acaba com as tropas caídas.
  - Enquanto o Chefe viver, cada rodada traz a Onda normal da rodada, da Facção Preta, sem escolha, com o Chefe junto.
  - O Vazamento conta o Chefe vivo, como hoje.
- **Curva do Reinado**
  - Até a rodada 15, a curva continua a do ticket 12 da v7. Da 16 em diante, o orçamento e a vida dos inimigos crescem de forma composta por rodada, com números próprios no `Balance`.
  - Com o orçamento acima de 250 unidades, a Onda para em 250 e o orçamento que sobrou vira vida e dano para todos. O bônus de unidades do Brasão respeita o mesmo teto.
  - A escolta de um Chefe usa a mesma fração do orçamento que a da rodada 15 usa hoje.
- **Chefes**
  - Um Chefe é um valor próprio (qual dos quatro), com tipo de unidade, nome, texto da regra, tingimento, escala e números no `Balance`. Todos são da Facção Preta, e o Papel continua Sitiante, com exceção da Caçadora.
  - **O Conquistador**: ao chegar a 50% da vida, +50% de cadência e +30% de velocidade até o fim da Batalha. Numa revanche abaixo de 50%, já começa furioso.
  - **O Guardião**: recebe metade do dano com ao menos 1 inimigo da escolta a até 3 tiles. Usa o caminho de redução de dano que já existe. Poderes também são reduzidos.
  - **A Caçadora**: prioriza arqueiros e monges do jogador, e a flecha causa dano em área pequena.
  - **O Profeta**: cura como um monge e, a cada 12 s, chama 6 inimigos comuns da rodada pela entrada, até 5 vezes por Batalha. Os reforços contam no teto de inimigos vivos.
  - Fuga: ao cair o Chefe, a Onda restante sai da luta, não ataca, não paga ouro e não conta como abate. A câmera lenta do golpe final já existe e passa a valer para todos. O castelo não cai durante ela: o golpe final decide a Batalha, mesmo com o castelo prestes a cair.
- **Traço permanente**
  - Lista da run com até 3 Traços, zerada no início da run. A escolha oferece 2 Traços que ainda não são permanentes. Com 3, a escolha não aparece mais.
  - A Onda usa a união dos permanentes com os da opção do Espólio, então pode ter até 5. O Espólio sorteia só entre os que não são permanentes.
  - A opção sem Traço passa a mostrar "Só os permanentes" quando houver algum. O prêmio continua pelo número de Traços da opção.
  - Valem para a escolta e para a Onda da revanche, mas não para o Chefe, que nunca tem Traço.
  - O tingimento mistura no máximo os 2 Traços do Espólio; os permanentes aparecem só como ícones.
  - Traços repetidos não existem: a Onda é um conjunto.
- **Níveis**
  - O limite por carta continua 3 e o nível deixa de ter máximo. As tabelas por nível de vida, dano e Torre valem até o 3; dali em diante, cada nível multiplica o valor do nível 3 por 1,25.
  - Preço: 100 para o nível 4 e +50 a cada nível, por construção.
  - Vale para Quartel, Lançaria, Arquearia, Monastério, Torre e Mercado. No Monastério, a cura cresce no mesmo fator. No Mercado, cada nível soma renda.
  - O Alojamento não passa do 3: o efeito dele é número de tropas, que tem teto.
  - O número de tropas não cresce acima do nível 3.
  - Uma construção com Aprimoramento ou Especialização pendente não sobe até a escolha ser feita.
  - Cartas de construção de nível 3 ou mais continuam fora do peso de "pode subir". Fusões que pedem nível 3 aceitam 3 ou mais.
  - Subir de nível é uma mensagem com o Lote, validada no Planejamento como as outras ordens.
- **Clique no Tabuleiro**
  - Com uma carta selecionada, o clique continua jogando a carta.
  - Sem carta selecionada, o clique numa construção abre o painel com "Mover (preço)" e "Subir nível (preço)", e o clique no Castelo abre o das Obras. Clique direito e Esc fecham.
- **Obras**
  - Estado da run com a quantidade de cada Obra, zerado no início da run. Comprar é uma mensagem validada no Planejamento.
  - **Muralhas reforçadas**: +25% da vida máxima original do castelo por compra, curando esse valor. 80 de ouro, +40 a cada compra.
  - **Torreão**: o castelo atira como uma Torre de nível 1, e cada compra seguinte sobe a força como um nível de Torre. 120 de ouro, +60 a cada compra. O relatório da Batalha mostra dano e abates do Castelo. Não recebe Melhorias.
  - **Segunda Reserva**: 150, uma vez. A Reserva passa a ter 2 espaços, cada um com as regras atuais, e a tela mostra os dois.
  - **Corte ampliada**: 250, uma vez. +1 carta por Mão a partir da próxima distribuição, somada às Relíquias que mudam o tamanho da Mão. A tela precisa caber a Mão máxima com a Lendária e as duas Reservas.
- **Exaustão**
  - Começa 90 s de tempo de jogo depois do Grito, em qualquer rodada.
  - A cura e a geração de Escudo param nos dois lados. Tropas e inimigos perdem por segundo uma fração da vida máxima, que cresce com o tempo e ignora Escudo e reduções. O Chefe não perde vida.
  - Mortes por Exaustão não têm autor, não pagam ouro e não disparam explosões nem retornos.
  - Os reforços do Profeta param de chegar.
- **Sprite separado do inimigo**
  - Cada inimigo do catálogo da Onda aponta para uma aparência (folhas de sprite, tingimento e escala), e a view lê só a aparência. Hoje todas apontam para as unidades do pacote. Nenhuma mudança visual além dos Chefes.
- **Bot**
  - Parte da política "tropas primeiro" do ticket 12 da v7.
  - Sem carta que caiba ou que interesse, a gulosa compra, nessa ordem: nível da construção de tropa mais forte, Muralhas com o castelo abaixo da metade, Torreão, Obras únicas, e só então troca a Mão. A poupadora faz o mesmo com o que passa do teto de Juros. A aleatória inclui tudo entre as jogadas válidas.
  - Traço permanente ao acaso. Todas continuam reinando depois da Vitória.
  - O relatório passa a separar vitória (rodada 15) de rodada final e mostra média, mediana e o maior dia, ouro parado no Reinado, Chefes que mais derrubam runs e Batalhas que chegaram à Exaustão. Uma run tem um teto de rodadas de segurança.
- **GDD**: cada ticket atualiza a parte que muda, inclusive "Modo infinito", que sai da lista de depois do MVP.
- **Sistemas finos**: calendário, curva, teto de inimigos, sorteio de Chefe, preços e fatores de nível, efeitos das Obras, união de Traços, Exaustão e decisões do bot ficam em funções livres testadas no próprio arquivo.

## Testing Decisions

- **Um bom teste** verifica o que se vê no jogo ou o resultado de uma regra pura, sem depender de nomes de sistemas.
- **Camada principal, cenários no `Sim`** (a mesma das versões anteriores, sem criar outra):
  - derrotar o Chefe da 15 grava a Vitória; continuar leva ao Espólio e às duas escolhas; cair depois mantém a Vitória e conta uma run e um Tributo;
  - encerrar pela tela de Vitória e pela Pausa entrega o Tributo;
  - perder as tropas para o Chefe com o castelo de pé traz o Chefe de volta com a mesma vida, e derrotá-lo na 16 dá a Vitória; vencer uma Onda sem derrotar o Chefe nunca dá;
  - um Chefe ainda vivo na rodada 20 não ganha companhia;
  - cada Chefe mostra sua regra: o Conquistador acelera abaixo da metade; o Guardião leva metade do dano com escolta e dano cheio sem ela; a Caçadora mira a Retaguarda; o Profeta chama reforços até o limite;
  - ao cair o Chefe, a escolta não paga ouro;
  - um Traço permanente aparece na Onda seguinte e não é oferecido no Espólio;
  - pagar sobe uma construção do 3 para o 4, e a tropa dela sai mais forte; sem ouro, ou no Alojamento, nada acontece;
  - cada Obra tem efeito visível: a vida máxima sobe, o castelo fere um inimigo, 2 cartas ficam guardadas, a Mão vem com 1 a mais;
  - uma luta só com monges dos dois lados termina.
- **Camada secundária, funções puras**: calendário com e sem revanche; curva sempre crescente entre respiros; teto de 250 preservando o orçamento total; sorteio de Chefe sem repetir; preço e fator por nível; união e limite de Traços; dano da Exaustão no tempo; escolhas do bot em estados montados à mão.
- **Prior art**: os testes do chefe e da câmera lenta em `rounds`, os da escolha pós-elite, os da Reserva, os de redução de dano da v6 e os testes puros da política do bot.
- **Testes atuais** que fixam o chefe lanceiro, a Vitória final, o nível máximo 3 e o texto "Rodada" são atualizados junto da regra.
- **Visual**: demos de captura para a tela de Vitória com as duas opções, os quatro Chefes, o painel das Obras, o painel da construção, a escolha do Traço permanente e o topo com 3 Traços. A demo `horde` confere o FPS com 250 inimigos fortes.

## Out of Scope

- Salvar no meio da run.
- Som e música: ficam para a v9.
- Eventos entre rodadas e momentos de glória, como avisos de abates: v9.
- Arte e classes novas de inimigos. A v8 só separa o inimigo do sprite.
- Cartas, Relíquias, Casas, Brasões e Fusões novas.
- Comprar Decretos fora da Mão.
- Tabuleiro maior que 5×5 e mais que 80 tropas vivas.

## Further Notes

- As decisões vieram de um grilling com o usuário, em 3 rodadas e 28 perguntas. Todas foram aceitas como recomendadas, menos o nome: Rodada continua no código e nos documentos, e "Dia" é só o texto mostrado.
- A v8 depende do ticket 12 da v7 (bot com tropas primeiro e curva até a 15), em andamento em outra sessão.
- O ouro parado do relatório é em parte limitação do bot, que nunca troca a Mão. O bot novo mede o tamanho real do problema.
- Regras fechadas ao escrever a spec, sem pergunta própria no grilling, que valem revisão: Traços permanentes não valem para o Chefe; o Alojamento não passa do nível 3; mortes por Exaustão não pagam ouro nem disparam efeitos; a Caçadora não é Sitiante; os números de cada Chefe e os aumentos de preço das Obras.
- Metas do balanceamento final, no Brasão 0, com a gulosa: a taxa de vitória do ticket 12 se mantém; entre as runs que vencem, a mediana de queda fica entre as rodadas 20 e 30; menos de 1% passa da 50; nenhuma run bate no teto de segurança; nenhum Chefe derruba mais que o dobro de outro.
- Ordem sugerida: "Dia" e sprite separado → fim da run e Reinado → Chefes e revanche → Traço permanente e Decreto → níveis e Obras → Exaustão e teto de inimigos → bot e balanceamento. Níveis, Obras e Exaustão não dependem do Reinado.
