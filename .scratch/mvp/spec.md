# Spec: MVP jogável (uma run de 15 rodadas)

Labels: ready-for-agent
Status: open

Fonte de design: [`docs/GDD.md`](../../docs/GDD.md). Vocabulário: [`GLOSSARY.md`](../../GLOSSARY.md). Protótipos de referência nas branches `prototype/combate-e-ia` e `prototype/interface`.

## Problem Statement

Hoje o jogo é só uma ilha com unidades que andam e podem ser selecionadas: não há recursos, construções, inimigos, rodadas nem cartas. O jogador abre o jogo e não tem o que fazer. O design do MVP está fechado no GDD, mas nada dele existe no código, e o código atual não tem como testar comportamento de jogo (só funções puras), então cada regra nova correria o risco de quebrar as anteriores sem ninguém perceber.

## Solution

Uma run completa jogável do início ao fim: o jogador começa com castelo, 3 peões e 2 guerreiros, coleta madeira, ouro e carne, constrói casas, quartéis e torres, treina tropas, defende o castelo de 15 ondas cada vez mais fortes (com elites nas rodadas 5 e 10 e um chefe na 15) e, entre as rodadas, escolhe cartas que melhoram a economia, as tropas e as construções, desbloqueiam unidades e construções ou dão Poderes ativos. A run termina em vitória ao derrotar o chefe ou em derrota quando o castelo cai.

Toda regra de jogo roda numa simulação sem janela, que os testes dirigem com as mesmas ordens que o jogador dá pelo mouse e teclado, com tempo em passos fixos e sorteio com semente.

## User Stories

### Run e rodadas

1. Como jogador, quero começar a run com castelo, 3 peões, 2 guerreiros e um pouco de madeira e ouro, para conseguir fazer a primeira casa ou a primeira tropa logo de cara.
2. Como jogador, quero que cada rodada siga Preparação, Cerco e fim da rodada, para entender sempre em que momento estou.
3. Como jogador, quero 120 s de Preparação na primeira rodada e 75 s nas demais, para ter tempo de aprender sem que o jogo fique arrastado.
4. Como jogador, quero ver um cronômetro na Preparação, para planejar o que dá tempo de fazer.
5. Como jogador, quero um botão "Começar já" que encerra a Preparação e me dá ouro proporcional ao tempo restante, para ser recompensado quando estou pronto antes.
6. Como jogador, quero receber a renda fixa de ouro no início de cada Preparação, para sempre ter algum ouro para treinar.
7. Como jogador, quero que minhas unidades se curem totalmente no início de cada Preparação, exceto as com Fome, para começar cada rodada inteiro se eu tiver alimentado o exército.
8. Como jogador, quero que construções e castelo não se recuperem sozinhos, para que reparar e proteger o castelo seja uma decisão.
9. Como jogador, quero que o Cerco comece automaticamente quando o cronômetro zera, para que o ritmo não dependa de eu lembrar.
10. Como jogador, quero que a economia continue durante o Cerco, para que peões longe da luta sigam produzindo.
11. Como jogador, quero poder construir e treinar durante o Cerco, para reagir ao que a onda está fazendo.
12. Como jogador, quero que o Cerco termine quando todos os inimigos da onda morrerem, sem limite de tempo, para que a vitória na rodada dependa de vencer a onda.
13. Como jogador, quero que, se o castelo perder 25% da vida máxima numa rodada, os inimigos restantes fujam e o Cerco termine, para que uma rodada ruim não acabe a run sozinha.
14. Como jogador, quero perder a run imediatamente se o castelo chegar a zero, para que a derrota seja clara.
15. Como jogador, quero que o jogo pause no fim da rodada, para cuidar da manutenção, ler o resumo e escolher a carta sem pressa.
16. Como jogador, quero que a manutenção seja cobrada no fim de cada rodada (1 carne por unidade), para que a carne tenha função.
17. Como jogador, quero que os peões comam primeiro e depois as tropas mais antigas, para saber quem fica com fome quando falta carne.
18. Como jogador, quero que unidades sem manutenção entrem em Fome na rodada seguinte (−25% de dano e sem cura no início da Preparação), sem morrer, para que faltar carne doa mas não seja catastrófico.
19. Como jogador, quero ver um resumo da rodada (abatidos e ouro ganho, dano no castelo, carne gasta, unidades com Fome) por 3 s antes das cartas, para entender o que aconteceu.
20. Como jogador, quero que a próxima Preparação comece logo após a Escolha de carta, para que o ciclo não tenha telas mortas.
21. Como jogador, quero vencer a run imediatamente ao derrotar o chefe da rodada 15, sem manutenção nem carta, para que o final seja marcante.
22. Como jogador, quero ver uma tela de vitória ou derrota com as estatísticas da run, para saber como fui.
23. Como jogador, quero pausar com Esc a qualquer momento e poder olhar o mapa, mas sem dar ordens, para parar sem trapacear.
24. Como jogador, quero continuar, reiniciar a run ou sair a partir da pausa, para controlar a sessão.

### Economia e coleta

25. Como jogador, quero mandar um peão para uma árvore, pedra de ouro ou ovelha com clique direito, para começar a coletar.
26. Como jogador, quero que o peão trabalhe na fonte, leve a Carga até o castelo e repita sozinho, para não precisar microgerenciar cada viagem.
27. Como jogador, quero que o castelo seja o único ponto de entrega, para que a distância das fontes ao castelo importe.
28. Como jogador, quero que o peão procure sozinho a fonte mais próxima do mesmo tipo quando a dele esgotar, e pare se não houver nenhuma por perto, para não perder tempo nem atravessar o mapa sem querer.
29. Como jogador, quero que peões sem ordem fiquem parados, para que eu decida onde cada um trabalha.
30. Como jogador, quero que as pedras de ouro encolham visualmente conforme esgotam e sumam ao acabar, para ver quanto ouro resta no mapa.
31. Como jogador, quero que árvores virem toco ao acabar e voltem a crescer depois de algumas rodadas, para que a madeira seja renovável mas não infinita a curto prazo.
32. Como jogador, quero que ovelhas morram ao serem abatidas e novas apareçam no pasto entre rodadas até um limite, para que a carne se renove devagar.
33. Como jogador, quero ver madeira, ouro, carne e população sempre no topo da tela, para decidir o que dá para fazer.
34. Como jogador, quero que recursos nunca se percam e o estoque não tenha limite, para poder poupar para algo grande.
35. Como jogador, quero ganhar ouro proporcional aos pontos de cada inimigo abatido, para que defender bem também financie a próxima rodada.
36. Como jogador, quero que o limite de população seja a base do castelo mais o bônus de cada casa, para entender por que preciso de casas.
37. Como jogador, quero não conseguir treinar quando não há espaço de população, com aviso claro, para entender o bloqueio.
38. Como jogador, quero que ninguém morra se uma casa cair e a população passar do limite, só que eu não consiga treinar até abrir espaço.

### Unidades e treino

39. Como jogador, quero treinar peões no castelo, guerreiros e lanceiros no quartel, arqueiros na arquearia e monges no monastério, para que cada construção tenha um papel.
40. Como jogador, quero uma fila de treino por construção, com tempo de treino, para enfileirar vários de uma vez.
41. Como jogador, quero pagar o ouro ao enfileirar e receber de volta ao cancelar, para poder corrigir um erro sem perder recurso.
42. Como jogador, quero definir o ponto de encontro de uma construção de treino com clique direito, para que as tropas novas vão direto para onde preciso.
43. Como jogador, quero que, sem ponto de encontro, as unidades novas fiquem ao lado da construção.
44. Como jogador, quero que o guerreiro seja linha de frente resistente, o lanceiro acerte todos em linha com alcance maior, o arqueiro acerte sempre de longe e o monge cure o aliado ferido mais próximo, para que compor o exército seja uma escolha.
45. Como jogador, quero que a flecha do arqueiro siga o alvo e suma se ele morrer no caminho, para que o arqueiro seja confiável.
46. Como jogador, quero que o monge nunca cure construções, para que reparo e cura sejam coisas distintas.
47. Como jogador, quero que não haja fogo amigo, para posicionar tropas sem medo de ferir aliados.
48. Como jogador, quero que melhorias de cartas afetem todas as unidades do tipo, inclusive as já existentes, para que a carta valha na hora.

### Construção

49. Como jogador, quero escolher uma construção na barra de comando com um peão selecionado e posicioná-la em qualquer grama, alinhada à grade, para planejar minha base livremente.
50. Como jogador, quero ver uma prévia da construção no cursor, indicando se o local é válido, para não errar o posicionamento.
51. Como jogador, quero que o posicionamento seja recusado sobre construções, fontes, unidades ou fora da grama.
52. Como jogador, quero pagar a madeira ao posicionar e recebê-la de volta se cancelar a Fundação, para poder mudar de ideia.
53. Como jogador, quero que os peões selecionados construam a Fundação; sem seleção, o peão parado mais próximo; sem nenhum parado, ela espera.
54. Como jogador, quero que mais peões numa mesma Fundação acelerem a obra.
55. Como jogador, quero que a Fundação já bloqueie a passagem e tenha pouca vida, e que a madeira se perca se ela for destruída.
56. Como jogador, quero que construções bloqueiem a passagem de aliados e inimigos, para criar funis.
57. Como jogador, quero poder cercar o castelo por completo, sabendo que os inimigos vão derrubar um ponto da muralha.
58. Como jogador, quero mandar peões repararem construções danificadas gastando madeira proporcional ao dano, para manter a defesa de pé.
59. Como jogador, quero que o castelo não possa ser reparado, só recuperado por cartas, para que cada dano nele pese.
60. Como jogador, quero demolir uma construção e receber 50% da madeira de volta, para corrigir o layout da base.
61. Como jogador, quero que torres ataquem sozinhas o inimigo mais próximo no alcance, sem guarnição.
62. Como jogador, quero que construções destruídas sumam com efeito de fogo ou explosão, para perceber a perda.

### Seleção, ordens e controles

63. Como jogador, quero selecionar com clique ou arrastando uma caixa, e adicionar com Shift, como já funciona hoje.
64. Como jogador, quero que clique direito mova a tropa ignorando inimigos e que o destino vire seu novo Posto, para recuar ou reposicionar.
65. Como jogador, quero que A + clique direito mova a tropa atacando quem aparecer no caminho.
66. Como jogador, quero botões Parar e Segurar posto para as tropas selecionadas.
67. Como jogador, quero que uma ordem tenha prioridade sobre a IA até ser concluída.
68. Como jogador, quero mover a câmera com WASD, setas ou arrastando com o botão do meio, e dar zoom com a roda, como já funciona.
69. Como jogador, quero apertar `.` ou clicar no selo de peões parados para selecionar o próximo peão parado e levar a câmera até ele.
70. Como jogador, quero que Esc cancele a escolha de alvo ou o posicionamento antes de pausar.

### Combate e IA

71. Como jogador, quero que minhas tropas ataquem sozinhas o inimigo mais próximo dentro do raio de detecção (~5 tiles), para não precisar comandar cada golpe.
72. Como jogador, quero que tropas revidem quem as atacar de fora do raio, desde que o atacante esteja dentro da Coleira.
73. Como jogador, quero que tropas larguem a perseguição ao passar da Coleira (~6 tiles do posto) e voltem ao posto ignorando inimigos, para que a defesa não se desmonte.
74. Como jogador, quero que inimigos marchem até o castelo pelo menor caminho, contornando construções.
75. Como jogador, quero que inimigos ataquem primeiro unidades no raio, depois torres no raio, e só outras construções quando bloqueiam o caminho, para que muralhas funcionem como obstáculo e não como isca.
76. Como jogador, quero que, sem caminho livre, inimigos derrubem a construção que bloqueia o caminho de menor custo e sigam pela brecha.
77. Como jogador, quero que peões fujam para o castelo quando um inimigo chega a ~4 tiles e fiquem abrigados até a onda inteira morrer, voltando ao trabalho sozinhos depois.
78. Como jogador, quero que peões longe da onda continuem trabalhando.
79. Como jogador, quero que unidades colidam entre si e não se sobreponham.
80. Como jogador, quero que o pathfinding use 8 direções sem cortar cantos de construções.

### Ondas e inimigos

81. Como jogador, quero ver durante toda a Preparação a prévia da próxima onda: facção, tipos, quantidades e pontos de surgimento.
82. Como jogador, quero que rodadas de elite (5 e 10) e o chefe (a partir da 13) apareçam em destaque na prévia.
83. Como jogador, quero enfrentar facções por cor com composições diferentes (vermelha equilibrada, amarela de arqueiros, roxa de lanceiros e monges, preta de elite e chefe).
84. Como jogador, quero que os tipos inimigos entrem aos poucos (guerreiro desde a 1, arqueiro a partir da 3, lanceiro da 5, monge da 8), para aprender um de cada vez.
85. Como jogador, quero que inimigos saiam da água com respingo em até 3 pontos fixos na beira da ilha (1 no início, 2 a partir da rodada 6, 3 a partir da 11).
86. Como jogador, quero que a onda entre em grupos espaçados por ~10 s, para que a luta tenha ritmo.
87. Como jogador, quero que as ondas cresçam por orçamento de pontos (rápido no começo, linear depois), com respiros nas rodadas 6, 11 e 14.
88. Como jogador, quero que elites tenham ~4× vida e ~2× dano e valham mais pontos.
89. Como jogador, quero que a vida dos inimigos cresça um pouco a cada rodada.
90. Como jogador, quero enfrentar na rodada 15 um lanceiro preto gigante que derruba qualquer construção no caminho, com uma escolta grande.
91. Como jogador, quero que haja um teto de inimigos vivos ao mesmo tempo, para que o jogo não trave.
92. Como jogador, quero que monges inimigos curem os inimigos.

### Cartas

93. Como jogador, quero receber uma oferta de 3 cartas diferentes no fim de cada rodada e escolher 1.
94. Como jogador, quero ver o tipo de cada carta pela cor (azul Melhoria, amarelo Desbloqueio, vermelho Poder, roxo Dádiva) e a raridade pelo brilho.
95. Como jogador, quero ver o contexto da carta ("Você tem 1 de 3", "Novo", "Ocupa 1 dos 4 espaços").
96. Como jogador, quero escolher a carta com as teclas 1–3 ou com o mouse.
97. Como jogador, quero trocar a oferta pagando ouro (a primeira troca da run é grátis, o preço sobe dentro da mesma escolha e volta ao início na rodada seguinte).
98. Como jogador, quero poder pular a escolha e ganhar um pouco de ouro.
99. Como jogador, quero que nas rodadas 1–3 a oferta tenha exatamente uma Melhoria, um Desbloqueio e um Poder, para conhecer os tipos.
100. Como jogador, quero que, depois da rodada 3, a oferta nunca tenha mais de 2 cartas do mesmo tipo.
101. Como jogador, quero que a raridade siga 65/30/5% (50/40/10% após rodadas de elite) e que um contador de azar escondido aumente a chance de rara a cada comum.
102. Como jogador, quero nunca ver cartas inúteis: nada para algo que não tenho nem posso ter, Desbloqueio já obtido, Melhoria no máximo ou sem o pré-requisito.
103. Como jogador, quero que cartas que combinam com o que já tenho apareçam com mais frequência (peso ×2).
104. Como jogador, quero que Dádivas apareçam como reserva quando não houver cartas válidas suficientes.
105. Como jogador, quero que Melhorias acumulem até o máximo de cada carta.
106. Como jogador, quero que Desbloqueios liberem lanceiros, arquearia ou monastério na hora.
107. Como jogador, quero que Dádivas apliquem o efeito imediatamente (recursos, peões, vida do castelo).
108. Como jogador, quero que as 37 cartas do GDD existam com seus efeitos.

### Poderes

109. Como jogador, quero ter até 4 Poderes, cada um num espaço com tecla 1–4.
110. Como jogador, quero que escolher de novo um Poder que já tenho aumente seus usos por rodada.
111. Como jogador, quero, ao escolher um 5º Poder, descartar um dos 4 ou desistir da carta.
112. Como jogador, quero usar um Poder a qualquer momento (Preparação ou Cerco) apertando a tecla e, se precisar, clicando no alvo; o botão direito cancela.
113. Como jogador, quero ver os usos restantes de cada Poder e o selo "recarrega próx. rodada" quando esgotar.
114. Como jogador, quero que os usos recarreguem no início de cada Preparação.

### Interface

115. Como jogador, quero um medalhão no topo com rodada (N/15), cronômetro e "Começar já · +N ouro" na Preparação, e uma faixa "Rodada N · Cerco · X inimigos" no Cerco.
116. Como jogador, quero ver a vida do castelo como uma espada, grande no Cerco com a marca do teto de 25% da rodada e pequena na Preparação.
117. Como jogador, quero um selo "N peões parados" visível só quando houver peões parados.
118. Como jogador, quero uma barra de comando embaixo com o retrato e a vida da seleção, os botões contextuais (construir, treinar e fila, ordens de combate) e os 4 Poderes.
119. Como jogador, quero ver custo e bloqueio ("Desbloqueio") nos botões de construir e treinar.
120. Como jogador, quero que a interface use os elementos de UI do pacote (papel, madeira, fitas, botões, espadas), para que combine com o jogo.

### Desenvolvedor

121. Como desenvolvedor, quero rodar a simulação do jogo sem janela nem assets, para testar regras em `cargo test`.
122. Como desenvolvedor, quero montar um cenário (mapa, unidades, construções, recursos, rodada) com poucas linhas, para escrever testes curtos.
123. Como desenvolvedor, quero dar ordens na simulação pela mesma via que o input do jogador usa, para testar o caminho real.
124. Como desenvolvedor, quero avançar o tempo em passos fixos, para que os testes sejam determinísticos.
125. Como desenvolvedor, quero que todo sorteio use um gerador com semente, para reproduzir ofertas de cartas e runs inteiras.
126. Como desenvolvedor, quero todos os números de balanceamento num lugar só, com os valores de referência como padrão, para ajustar o jogo sem caçar constantes e para isolar regras nos testes.
127. Como desenvolvedor, quero continuar usando o modo de captura de tela para conferir mudanças visuais.

## Implementation Decisions

### Arquitetura

- **Lógica separada do visual.** Cada assunto continua com um plugin no seu arquivo, mas expõe duas partes: a lógica (componentes, resources, regras, sistemas) e o visual (sprites, animações, gizmos, UI). O visual reage ao que a lógica cria (ex.: ao surgir uma unidade, ganha sprite e animação) e nunca é lido pela lógica. O jogo registra as duas partes; a simulação de teste registra só a lógica.
- **Ordens como mensagens.** Toda ação do jogador vira uma mensagem do Bevy, que a lógica consome: mover, mover atacando, parar, segurar posto, coletar, construir (tipo e tile), cancelar fundação, reparar, demolir, treinar, cancelar treino, definir ponto de encontro, começar o Cerco antes, usar Poder (e alvo), escolher carta, trocar oferta, pular, descartar Poder, pausar. O input do mouse e teclado e os testes escrevem as mesmas mensagens.
- **Estado da rodada como estado do Bevy.** Estados: Preparação, Cerco, fim da rodada (manutenção, resumo, Escolha de carta), vitória e derrota, mais a pausa como estado à parte. Os sistemas de lógica rodam condicionados ao estado.
- **Tempo da simulação** em passo fixo; a lógica usa o tempo fixo do Bevy, e a simulação de teste avança manualmente.
- **Sorteio** por uma resource de gerador com semente, usada pela oferta de cartas, raridade e qualquer outra aleatoriedade (variação visual da casa, ponto exato de respingo).
- **Balanceamento** numa resource única com todos os números do GDD: custos, atributos de unidades e construções, rendimento de fontes, carga, renda, ouro por abate e por adiantar, população, raios (detecção, coleira, fuga), orçamento de ondas, multiplicadores de elite e chefe, pesos de raridade e contador de azar, efeitos e máximos das cartas, usos dos Poderes, preços de troca e pular. Os valores de referência do GDD são o padrão; os ainda não definidos recebem um chute inicial razoável, documentado no próprio valor padrão.
- **Mapa em grade lógica.** O mapa vira uma grade de tiles com ocupação (grama livre, água, fonte, construção, fundação). Posicionamento, colisão com construções e pathfinding consultam a grade. As posições das fontes, dos 3 pontos de surgimento, do castelo e do pasto ficam na definição do mapa fixo.

### Módulos

- **Grade do mapa e pathfinding**: ocupação por tile, validação de posicionamento, caminho em 8 direções sem cortar cantos, e "construção de menor custo bloqueando o caminho" para quando não há caminho livre. Interface: consultar ocupação, ocupar/liberar área, achar caminho entre tiles, achar o obstáculo a derrubar.
- **Economia**: estoque de recursos, fontes com quantidade (ouro com 6 estágios visuais, árvore com toco e recrescimento por rodadas, ovelhas com renascimento até um limite), ciclo de coleta do peão (ir, trabalhar, levar a Carga, repetir, procurar outra fonte), renda fixa, ouro por abate, manutenção com ordem de alimentação e Fome, população.
- **Unidades**: tipos (Peão, Guerreiro, Lanceiro, Arqueiro, Monge), 5 atributos, Posto, vida, estado de Fome; movimento com colisão entre unidades (separação por empurrão); flecha teleguiada.
- **Construções**: tipos (Castelo, Casa, Quartel, Torre, Arquearia, Monastério), Fundação e obra por peões, reparo, demolição, fila de treino com reembolso, ponto de encontro, torre que atira, destruição.
- **Combate e IA**: IA das tropas (raio de detecção, coleira, revide, monge curando), IA dos inimigos (marcha, prioridade de alvo, derrubar obstáculo), fuga e abrigo dos peões, golpe em linha do lanceiro, dano, morte e remoção. As regras seguem o protótipo `prototype/combate-e-ia`.
- **Ondas**: tabela de facções e tipos por rodada, orçamento por rodada, elites e chefe, pontos de surgimento ativos, entrada em grupos, teto de inimigos vivos, prévia da onda (calculada antes do Cerco e mostrada na Preparação), teto de dano de 25% com fuga.
- **Ciclo da rodada**: cronômetro, adiantar com bônus, transições de estado, cura e renda no início da Preparação, fim do Cerco, manutenção, resumo, vitória e derrota, pausa sem ordens, reinício da run.
- **Cartas**: catálogo das 37 cartas como dados (tipo, raridade, máximo, pré-requisito, etiquetas de sinergia, efeito), coleção do jogador, gerador de oferta (regras das rodadas 1–3, máximo de 2 por tipo, raridade com contador de azar, filtro, peso de sinergia, Dádiva de reserva), troca com preço crescente, pular. Os efeitos de Melhoria são modificadores consultados pelos outros módulos (ex.: dano do guerreiro = base × modificadores), não mudanças diretas nos números.
- **Poderes**: 4 espaços, usos por rodada, recarga, mira no mapa, efeitos (área de dano, buff temporário, coleta em dobro, cura em área, fogo contínuo, explosão).
- **Entrada**: traduz mouse e teclado em mensagens de ordem (seleção atual, clique direito, A + clique, teclas 1–4, `.`, Esc, posicionamento de construção com prévia).
- **Visual de mundo**: sprites e animações de unidades, construções, fontes e inimigos; flip por direção; ordenação por Y; efeitos do pacote (respingo, fogo, explosão, poeira); marcadores de seleção, prévia de posicionamento.
- **Interface**: HUD e telas sobrepostas conforme o protótipo `prototype/interface` (barra de comando, medalhão, espada do castelo, selo de peões parados, prévia da onda, resumo, cartas, pausa, vitória e derrota), com UI do Bevy e os 9-slices do pacote.
- **Simulação de teste**: um construtor de `App` sem janela com só os plugins de lógica, uma resource de balanceamento ajustável, semente fixa, helpers para montar cenários (spawnar unidades, construções e fontes em tiles, definir recursos e rodada), enviar ordens e avançar N segundos de tempo fixo.

### Interações específicas

- O estado inicial da run (castelo, 3 peões, 2 guerreiros, recursos iniciais) substitui as 4 guerreiros e 3 peões que o código cria hoje.
- O peão abrigado some do mapa dentro do castelo e reaparece na porta ao sair.
- "Começar já" e o resumo usam os mesmos números da resource de balanceamento.
- A prévia da onda é gerada no início da Preparação e a onda do Cerco é exatamente a da prévia.
- Com o jogo pausado, a entrada não emite ordens, só movimento de câmera.

## Testing Decisions

- **Um bom teste** verifica comportamento visível de fora: dado um cenário e uma sequência de ordens e tempo, o estado do mundo (recursos, vida, posições, quem está vivo, estado da rodada, oferta de cartas) é o esperado. Não verifica componentes internos, ordem de sistemas nem valores intermediários.
- **Seam principal: a simulação sem janela.** Todos os comportamentos de jogo são testados por ela, com ordens enviadas pela mesma via do input. Exemplos:
  - peões coletando por 60 s entregam a quantidade esperada;
  - fonte esgotada faz o peão procurar outra;
  - Fundação sem peões não progride;
  - fila de treino cancelada devolve o ouro;
  - tropa passa da coleira e volta;
  - muralha completa leva os inimigos a derrubar o obstáculo de menor custo;
  - peão se abriga e volta só quando a onda morre;
  - castelo perde 25% e o Cerco termina com fuga;
  - manutenção com carne insuficiente deixa a tropa mais nova com Fome;
  - Preparação adiantada paga o ouro certo;
  - derrota quando o castelo zera, vitória ao matar o chefe;
  - escolher Esgrima aumenta o dano de guerreiros já existentes;
  - o 5º Poder exige descartar.
- **Funções puras** continuam com testes unitários no próprio arquivo:
  - orçamento da onda por rodada;
  - sorteio de raridade e contador de azar;
  - filtro e pesos da oferta;
  - regra das rodadas 1–3;
  - preço crescente da troca;
  - pathfinding na grade;
  - validação de posicionamento;
  - teto de dano;
  - ordem de alimentação;
  - bônus por adiantar;
  - estágio visual da pedra de ouro.
- **Os testes ajustam o balanceamento** para isolar regras (ex.: vida 1, dano alto, tempo de obra curto) em vez de depender dos números padrão, para não quebrarem a cada ajuste de balanceamento.
- **Visual e interface** não têm testes automáticos; são conferidos com o modo de captura de tela.
- **Prior art**: os testes unitários existentes em cada arquivo de `src/` (passo de movimento, offsets de formação, limite da câmera, tiles de borda, próximo frame de animação). Ainda não há testes de simulação; o primeiro ticket cria a base.

## Out of Scope

- Feedback visual de dano e morte além do mínimo (sumir ao morrer, efeito do pacote ao destruir construção): números de dano, tremor de câmera, partículas extras.
- Menu inicial, tutorial e dicas; a run começa ao abrir o jogo.
- Seleção de dificuldade.
- Ajuste fino de balanceamento; o MVP sai com os números de referência e chutes iniciais.
- Tudo o que o GDD lista como fora do escopo: outros reis, IA rival, mapa procedural, meta-progressão, som, salvar no meio da run, multiplayer, controle de velocidade, cartas sem assets e de risco e recompensa.

## Further Notes

- Os protótipos são referência de comportamento e visual, não código a portar: `prototype/combate-e-ia` (regras de IA e cenários de teste prontos para virar testes de simulação) e `prototype/interface` (layout e recortes 9-slice dos elementos de UI).
- Regras do projeto valem para toda a implementação: sem comentários no código, identificadores em inglês, `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando antes de cada commit.
- O primeiro build do Bevy é lento; builds incrementais são rápidos.
