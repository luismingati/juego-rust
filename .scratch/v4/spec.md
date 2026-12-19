# Spec v4: IA de Batalha (Choque de linhas)

**Status:** ready-for-agent

## Problem Statement

Na Batalha, as tropas e os inimigos se juntam num bolo e ficam se empurrando sem parar: a unidade de trás tenta chegar no alvo, desloca o aliado que já está batendo, ele volta, e o bolo inteiro treme e escorrega. Numa simulação de 8 contra 8, uma unidade chegava a andar 600 px de vai-e-vem em 4 segundos. Uma tentativa de acabar com o empurrão de vez deixou as filas paradas, sem pressão nenhuma, e foi revertida: algum empurrão é desejável, desde que seja legível.

Além disso, a Batalha não tem forma: cada unidade escolhe o inimigo mais próximo no campo todo, arqueiros e monges seguem a frente sem regra clara quando são alcançados, todos os inimigos se comportam igual (tropa, depois torre, depois castelo) e a Facção escolhida no Espólio quase não muda como a Batalha acontece.

## Solution

A Batalha vira um **Choque de linhas**, simétrico para os dois lados:

- A **Linha de frente** (guerreiros na primeira fileira, lanceiros logo atrás atacando por cima) espera a Onda na **Linha de reunião**, numa linha vertical que acompanha a altura do inimigo, e avança só até o limite da **Zona de interceptação**; se alguém passa dela rumo ao castelo, a frente mais próxima recua para defendê-lo.
- No contato, os lados se empurram por **Peso** (guerreiro 3, lanceiro 2, arqueiro e monge 1; elites o dobro; o chefe muito mais). O Peso de quem está atrás soma ao da frente, e a frente mais leve cede aos poucos, a uma velocidade proporcional à diferença de Peso e com teto. Com Peso empatado, a linha fica parada e só o dano decide. Não há limite: uma frente perdida pode ser empurrada para dentro do Tabuleiro até o castelo.
- Aliados nunca se empurram entre si: cada um tem sua vaga na formação. Só o contato entre lados opostos empurra.
- No choque, cada um bate em quem está em contato com ele. Quem morre é substituído por quem está atrás; sem reservas, a linha se aperta para o centro. Quem sobra contorna pelas pontas.
- A **Retaguarda** (arqueiros e monges) nunca luta corpo a corpo: o arqueiro recua atirando, o monge foge e o aliado mais próximo da frente vem socorrer. O arqueiro atira primeiro em Corredores que passaram da linha, depois em quem ameaça a Retaguarda, depois no centro do choque. O monge cura só por trás da linha durante o choque e no campo todo entre Investidas.
- Cada Onda chega em **Investidas**. Cada Investida marcha em bloco e forma sua própria linha ao avistar a frente aliada. Com duas Investidas ao mesmo tempo, a Linha de frente se divide proporcionalmente ao Peso de cada uma, a Retaguarda acompanha o grupo maior, e os grupos se juntam de novo quando uma ameaça acaba.
- Todo inimigo tem um **Papel**: comum (enfrenta as tropas), **Corredor** (contorna a linha pela ponta sem parar para lutar e vai ao castelo; encurralado, empurra com Peso 1) ou **Sitiante** (prioriza torres e construções). A Facção define a proporção: Vermelha só comuns, Amarela cerca de 30% Corredores, Roxa cerca de 30% Sitiantes, Preta uma mistura de cerca de 15% de cada, com o chefe sempre Sitiante.
- O chefe entra no Choque de linhas, mas a Linha de frente só o desacelera; matá-lo é tarefa de arqueiros, torres e Poderes.
- As **torres** atiram primeiro em Corredores, depois em Sitiantes, depois no inimigo mais próximo.

## User Stories

1. Como jogador, quero ver minhas tropas formarem uma parede diante da Onda, para entender de relance onde a Batalha vai acontecer.
2. Como jogador, quero que a Linha de frente espere na Linha de reunião, para que minhas torres e construções participem da defesa.
3. Como jogador, quero que a Linha de frente acompanhe a altura do grupo inimigo que se aproxima, para que ninguém passe por um flanco vazio sem motivo.
4. Como jogador, quero que a Linha de frente avance só até o limite da Zona de interceptação, para que a Batalha não se espalhe pelo mapa inteiro.
5. Como jogador, quero que minha frente volte para defender o castelo quando um inimigo passa da Zona de interceptação, para que o castelo não fique sozinho.
6. Como jogador, quero que guerreiros fiquem na primeira fileira e lanceiros logo atrás atacando por cima, para que combinar Quartel e Lançaria valha a pena.
7. Como jogador, quero que lanceiros ocupem a primeira fileira quando não houver guerreiros, para que um exército só de lanceiros ainda forme linha.
8. Como jogador, quero ver as duas frentes se empurrarem no contato, para sentir o choque entre exércitos.
9. Como jogador, quero que o lado com mais Peso empurre o outro aos poucos, para que a composição do meu exército tenha efeito visível.
10. Como jogador, quero que o Peso de quem está atrás some ao da frente, para que a segunda fileira faça força de verdade.
11. Como jogador, quero que, com Peso empatado, a linha fique parada e só o dano decida, para que o choque seja estável e legível.
12. Como jogador, quero que uma frente perdida possa ser empurrada para dentro do Tabuleiro até o castelo, para que perder o choque doa e seja visível.
13. Como jogador, quero que meus aliados não se acotovelem dentro da própria linha, para que a Batalha não trema.
14. Como jogador, quero que cada unidade no choque bata em quem está em contato com ela, para que ninguém atravesse a briga trocando de alvo.
15. Como jogador, quero que o buraco deixado por quem morre seja fechado por quem está atrás, para que a parede se mantenha.
16. Como jogador, quero que uma linha sem reservas se aperte para o centro, para ver que estou perdendo a frente.
17. Como jogador, quero que as unidades que sobram contornem pelas pontas da linha inimiga, para que a quantidade de tropas também importe.
18. Como jogador, quero que meus arqueiros recuem atirando quando um inimigo os alcança, para que eles não morram em corpo a corpo.
19. Como jogador, quero que meu monge fuja para trás da linha quando é alcançado, para não perder o curandeiro.
20. Como jogador, quero que a tropa da frente mais próxima socorra a Retaguarda alcançada, para que os flancos tenham defesa.
21. Como jogador, quero que meus arqueiros atirem primeiro nos Corredores que passaram da linha, para proteger o castelo.
22. Como jogador, quero que meus arqueiros atirem em seguida em quem ameaça a Retaguarda, para proteger meus monges e arqueiros.
23. Como jogador, quero que, fora isso, meus arqueiros concentrem o dano no centro do choque, para que a parede empurre onde o dano cai.
24. Como jogador, quero que o monge cure só por trás da linha durante o choque, para que ele não atravesse a Batalha e morra.
25. Como jogador, quero que o monge procure feridos no campo todo entre Investidas, para que o exército se recupere entre um grupo e outro.
26. Como jogador, quero que cada Investida inimiga marche em bloco e forme a própria linha, para que os inimigos sigam as mesmas regras que eu.
27. Como jogador, quero que os inimigos tenham Retaguarda com o mesmo comportamento da minha, para que a Batalha seja simétrica e previsível.
28. Como jogador, quero que minha Linha de frente se divida quando duas Investidas chegam ao mesmo tempo, para defender as duas entradas.
29. Como jogador, quero que essa divisão seja proporcional ao Peso de cada Investida, para que a ameaça maior receba mais gente.
30. Como jogador, quero que a Retaguarda acompanhe o grupo maior quando a frente se divide, para que o apoio fique onde a briga é mais pesada.
31. Como jogador, quero que os grupos se juntem de novo quando uma das ameaças acaba, para voltar a ter uma linha única.
32. Como jogador, quero que inimigos Corredores contornem minha linha pela ponta e corram para o castelo, para que eu precise de torres e arqueiros e não só de parede.
33. Como jogador, quero que as tropas por onde o Corredor passa o ataquem sem sair da linha, para que a formação não se desfaça atrás dele.
34. Como jogador, quero que um Corredor encurralado empurre como qualquer unidade de Peso 1, para que ele não atravesse paredes.
35. Como jogador, quero que inimigos Sitiantes ataquem torres e construções primeiro, para que posicionar construções seja uma decisão tática.
36. Como jogador, quero que a Facção Vermelha traga só inimigos comuns, para aprender o Choque de linhas nas primeiras rodadas.
37. Como jogador, quero que a Facção Amarela traga Corredores e a Roxa traga Sitiantes, para que escolher a Facção no Espólio seja uma decisão tática.
38. Como jogador, quero que a Facção Preta misture os Papéis, para que elites e chefe exijam um exército completo.
39. Como jogador, quero que o chefe seja Sitiante, entre no choque e só seja desacelerado pela minha frente, para que matá-lo dependa de dano, torres e Poderes.
40. Como jogador, quero que as torres atirem primeiro nos Corredores e depois nos Sitiantes, para que as torres sejam a resposta natural às Facções Amarela e Roxa.
41. Como jogador, quero que, sem Corredores nem Sitiantes no alcance, a torre atire no inimigo mais próximo, para que ela nunca fique parada.
42. Como jogador, quero que toda a tropa volte à Linha de reunião em formação quando não há inimigo a interceptar, para estar pronta para a próxima Investida.
43. Como desenvolvedor, quero cenários de Batalha no `Sim` que meçam o vai-e-vem de cada unidade, para que o tremor não volte sem um teste falhar.
44. Como desenvolvedor, quero Peso, velocidade de recuo, teto, Zona de interceptação e proporções de Papel no `Balance`, para ajustar a sensação sem mexer nas regras.

## Implementation Decisions

- **Vocabulário:** Linha de reunião, Zona de interceptação, Linha de frente, Retaguarda, Choque de linhas, Peso, Investida e Papel já estão no glossário. Os grupos que hoje se chamam "group" na geração da Onda passam a ser a Investida.
- **Assuntos tocados:** `units` (IA aliada, IA inimiga, separação de corpos, cura e tiro), `rounds` (geração da Onda em Investidas e sorteio de Papel por Facção), `buildings` (prioridade de alvo da torre) e `core` (números no `Balance`). Nenhum assunto novo é criado.
- **Peso:** um valor por tipo de unidade no `Balance` (guerreiro 3, lanceiro 2, arqueiro 1, monge 1), multiplicado para elites (×2) e para o chefe (valor alto e próprio). A Casa do Ferro poderá alterar o Peso no futuro, mas não nesta spec.
- **Separação de corpos:** troca o empurrão simétrico atual por duas regras:
  - **Entre aliados:** cada unidade tende à sua vaga na formação, e a sobreposição se resolve suavemente, sem empurrar o colega para fora do alcance do alvo.
  - **Entre lados opostos:** o contato aplica o empurrão do Choque de linhas, com a frente mais leve recuando a uma velocidade proporcional à diferença de Peso, com teto.
- **Formação:** uma função pura monta as vagas da Linha de frente a partir das unidades disponíveis, da altura do inimigo e da posição da linha:
  - guerreiros na primeira fileira e lanceiros na segunda;
  - lanceiros sobem para a primeira fileira na falta de guerreiros;
  - espaçamento fixo;
  - aperto para o centro quando faltam unidades;
  - sobras viram contornadores pelas pontas.
  As vagas são recalculadas quando alguém morre ou quando a ameaça muda de altura.
- **Postura aliada:**
  - a Linha de frente fica na Linha de reunião e avança até o limite da Zona de interceptação (algo como 6 tiles, no `Balance`);
  - se um inimigo passa desse limite rumo ao castelo, a frente mais próxima recua para defender;
  - sem inimigo a interceptar, todos voltam à Linha de reunião em formação.
- **Divisão por Investida:** com mais de uma ameaça ativa, a Linha de frente se reparte proporcionalmente ao Peso de cada Investida, e a Retaguarda acompanha o grupo maior. Os grupos se juntam de novo quando uma ameaça acaba.
- **Alvo no choque:** quem está em contato com um inimigo bate nele e não troca de alvo. A escolha por distância e ameaça ao castelo (com a margem anti-troca atual) vale só para quem ainda não está no choque.
- **Retaguarda:**
  - o arqueiro mantém distância do inimigo que o alcança, recuando enquanto atira;
  - o monge foge para trás da linha;
  - a tropa da frente mais próxima é designada para socorrer.
  - **Prioridade de tiro do arqueiro:** Corredor que passou da linha, depois inimigo que ameaça a Retaguarda, depois inimigo da frente adversária mais próximo do centro do choque.
  - **Cura do monge:** limitada ao alcance a partir de trás da linha enquanto houver choque. Sem inimigos no campo, a busca no campo todo continua como hoje.
- **IA inimiga simétrica:** a Investida marcha em bloco e, ao avistar a Linha de frente aliada, monta sua própria linha com as mesmas regras de vaga, Peso, Retaguarda e contorno. Corredores ficam fora da linha desde o início.
- **Papel:** um componente por inimigo, com os valores comum, Corredor e Sitiante, sorteado na geração da Onda conforme a proporção da Facção (no `Balance`).
  - **Corredor:** contorna a linha pela ponta e segue para o castelo. Encurralado, entra no choque com Peso 1.
  - **Sitiante:** prioriza torres e construções e reaproveita o comportamento atual de abrir caminho, que hoje existe só no chefe.
  - **Chefe:** sempre Sitiante.
- **Torres:** a escolha de alvo passa a ser Corredor, depois Sitiante, depois o mais próximo dentro do alcance.
- **Sistemas finos:** as regras (vagas, soma de Peso, velocidade de recuo, prioridades de alvo, divisão por Peso, sorteio de Papel) ficam em funções livres com testes no próprio arquivo, e os sistemas Bevy só aplicam o resultado, como pede o CLAUDE.md.

## Testing Decisions

- **Um bom teste** verifica comportamento visível na Batalha ou o resultado de uma regra pura. Não verifica componentes internos, nomes de sistemas ou a ordem em que as coisas acontecem.
- **Camada principal, cenários no `Sim`:**
  - a Linha de frente forma uma linha vertical na Linha de reunião;
  - guerreiros ficam na frente e lanceiros atrás;
  - o lado de Peso maior faz a frente adversária recuar, e com Peso empatado ela fica parada;
  - o vai-e-vem de cada unidade num choque embolado fica abaixo de um limite (como o teste de 8 contra 8 da tentativa revertida, que mediu ~600 px no código atual);
  - uma fila atrás da frente continua pressionando, em vez de parar: é a regressão da tentativa revertida;
  - a Retaguarda alcançada recua e a frente socorre;
  - um Corredor contorna a linha e chega ao castelo;
  - um Sitiante ataca construções primeiro;
  - duas Investidas simultâneas dividem a frente;
  - a frente volta ao castelo quando um inimigo passa da Zona de interceptação.
- **Camada secundária, funções puras:**
  - soma de Peso por fileira;
  - velocidade de recuo, com teto e empate;
  - montagem das vagas;
  - divisão proporcional ao Peso;
  - prioridade de alvo do arqueiro e da torre;
  - sorteio de Papel por Facção.
- **Prior art:**
  - os testes de reagrupamento na Linha de reunião e de a Retaguarda seguir a frente, na IA aliada;
  - o teste do monge que cura além da própria visão;
  - os testes de prioridade tropa/torre/castelo da IA inimiga;
  - os testes de composição e de pontos de entrada da Onda.
- **Testes atuais:** os que fixarem o comportamento antigo (alvo mais próximo no campo todo, separação simétrica, monge cruzando o campo durante o choque) devem ser atualizados para as novas regras, não apagados sem substituto.

## Out of Scope

- Controle manual das tropas durante a Batalha: o jogador continua usando só Poderes e velocidade.
- Novos tipos de unidade, sprites ou animações (por exemplo, uma animação de empurrar).
- Mudanças nas Casas, Relíquias ou Brasões para mexer no Peso ou nos Papéis.
- Balanceamento fino dos números: a spec fixa a forma das regras, e os valores iniciais vão para o `Balance`.
- Pathfinding novo: as unidades continuam usando o caminho atual pela grade.

## Further Notes

- As decisões vieram de um grilling com o usuário, com 24 perguntas, todas aceitas como recomendadas.
- A tentativa revertida mostrou duas coisas:
  - tirar o empurrão de quem está lutando parado acaba com o tremor;
  - fazer quem está atrás esperar mata a pressão da fila.
  O Peso somado pela segunda fileira existe justamente para manter a pressão sem o acotovelamento entre aliados.
- O termo "group" no código da Onda deve ser renomeado para Investida quando a geração da Onda for tocada.
