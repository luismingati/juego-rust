# Spec v9: profundidade da run (Doutrinas, Fusões novas com Códice, cartas sem teto e Façanhas)

**Status:** ready-for-agent

## Problem Statement

A run para de pedir decisões justamente quando o jogador tem mais ouro.

- **Os níveis altos são só números.** O nível 2 traz um Aprimoramento e o nível 3 uma Especialização. Do 4 em diante, cada nível pago multiplica vida e dano por 1,25 e mais nada. No Reinado, o ouro vira um botão apertado sem pensar.
- **Falta a árvore.** O jogador escolhe uma Especialização e a construção nunca mais muda de comportamento. Não há caminho para planejar.
- **Há pouca Fusão para descobrir.** São 5 Lendárias. Lançaria, Torre e Alojamento não têm nenhuma, e quem descobriu as cinco não tem mais segredo para buscar. Fora da run, o jogador não vê quantas existem nem quais já achou.
- **Quase tudo soma.** Efeitos iguais se somam e quase não há carta que multiplique, copie outra ou cresça durante a run. O pilar do jogo é o jogador se sentir um gênio por achar uma combinação que parece quebrar o jogo, e faltam as peças que fazem um número explodir.
- **O absurdo não fica registrado.** O Perfil guarda só o maior dia alcançado. Um golpe gigante ou uma cadeia enorme de explosões some quando a Batalha acaba.

## Solution

1. **Doutrina e Ápice**: as cinco construções com Especialização ganham dois níveis-marco. No nível 5, o jogador escolhe 1 entre 2 Doutrinas próprias da Especialização. No nível 8, a construção ganha o Ápice, que amplifica a Doutrina. A árvore inteira aparece desde a escolha da Especialização.
2. **Fusões novas e Códice**: as Fusões passam de 5 para 12, com Poder e Doutrina como Ingredientes. O Conselho ganha a aba Crônicas, com o Códice: as Fusões descobertas inteiras e as outras como silhuetas.
3. **Cartas que multiplicam, copiam e crescem**: sete cartas Raras sem teto de valor, entre elas o Espelho, que repete a Melhoria do Lote à esquerda.
4. **Façanhas**: maior golpe, maior cadeia e mais ouro num Espólio, mostrados na tela final e guardados no Perfil.
5. **Bot e balanceamento**: o bot escolhe Doutrinas, e o último ticket recalibra só o conteúdo novo.

As regras e as tabelas de conteúdo estão na seção 11 do `docs/GDD.md`. Esta spec não repete as tabelas: a tabela do GDD é a fonte do conteúdo.

## User Stories

### Doutrina

1. Como jogador, quero escolher 1 entre 2 Doutrinas quando uma construção chega ao nível 5, para o ouro do meio da run comprar uma decisão e não só atributo.
2. Como jogador, quero que as duas Doutrinas sejam próprias da Especialização daquela construção, para a escolha do nível 3 definir o caminho que vem depois.
3. Como jogador, quero que a Doutrina mude o comportamento do Esquadrão ou da Torre na Batalha seguinte, para eu ver o que comprei.
4. Como jogador, quero pagar pelo nível 5 o preço normal do nível e receber também o ×1,25, para a Doutrina não ser um custo a mais.
5. Como jogador, quero que a Doutrina use a mesma tela da Especialização, com as opções desvirando, para não aprender uma tela nova.
6. Como jogador, quero que o Planejamento só continue depois da escolha, para eu não ir para a Batalha com a Doutrina esquecida.
7. Como jogador com várias escolhas pendentes, quero que a Doutrina venha por último, depois de Traço permanente, Decreto, Aprimoramento e Especialização, para a ordem ser sempre a mesma.
8. Como jogador, quero que a construção com Doutrina pendente não suba de nível, para eu não pular a escolha sem querer.
9. Como jogador, quero que cada construção tenha a sua Doutrina, mesmo sendo duas do mesmo tipo e da mesma Especialização, para eu poder testar os dois caminhos na mesma run.
10. Como jogador, quero que a construção Lendária também escolha Doutrina e mantenha o efeito Lendário, para a Fusão não fechar a árvore.
11. Como jogador, quero que Mercado e Alojamento continuem como estão, para a regra de quem tem árvore ser simples: quem tem Especialização.
12. Como jogador, quero que mover a construção de Lote não mexa na Doutrina, para reorganizar o Tabuleiro sem perder nada.

### Ápice

13. Como jogador, quero que a construção ganhe o Ápice ao chegar ao nível 8, sem tela de escolha, para o caminho que escolhi ter um remate.
14. Como jogador, quero que o Ápice só amplifique a minha Doutrina, para eu entender o efeito sem ler uma regra nova.
15. Como jogador, quero um aviso visível no Tabuleiro quando a construção ganha o Ápice, para o nível 8 parecer um marco.
16. Como jogador, quero que os níveis depois do 8 continuem dando ×1,25, para o Reinado continuar tendo onde gastar.

### Ver a árvore

17. Como jogador, quero ver as duas Doutrinas embaixo de cada opção na tela de Especialização, para escolher no nível 3 já sabendo o que vem no 5.
18. Como jogador, quero ver a árvore inteira no painel da construção, com o caminho percorrido aceso, para saber onde estou e o que falta.
19. Como jogador, quero ver no painel em que nível vem a próxima escolha, para decidir se vale juntar ouro.
20. Como jogador, quero ver a Doutrina e o Ápice na Ficha, junto do Aprimoramento e da Especialização, para conferir uma construção sem abrir o painel.
21. Como jogador, quero ver o texto do Ápice ao escolher a Doutrina, para saber o que o nível 8 vai dar.

### Fusões novas

22. Como jogador, quero 7 Fusões novas, para ter segredos novos mesmo depois de descobrir as 5 antigas.
23. Como jogador, quero Lendárias para Lançaria, Torre e Alojamento, para toda construção ter um caminho até uma Lendária.
24. Como jogador, quero que um Poder possa ser Ingrediente, para os meus espaços de Poder também contarem na Fusão.
25. Como jogador, quero que uma Doutrina possa ser Ingrediente, para a árvore da construção e as Fusões se cruzarem.
26. Como jogador, quero que a Fusão que pede uma Doutrina aceite a construção em qualquer nível a partir do 5, para o Ápice não ser exigido.
27. Como jogador, quero que cada Lote aceite só uma transformação Lendária, para duas Fusões do mesmo tipo pedirem duas construções.
28. Como jogador, quero que um Ingrediente transformado em Lendária continue contando como Ingrediente de outra Fusão, para uma Fusão não fechar a porta de outra.
29. Como jogador, quero que as Fusões novas sigam as regras das antigas (4ª carta garantida, uma vez por run, volta à Mão se não for jogada), para não haver duas regras de Lendária.
30. Como jogador que nunca descobriu a Fusão, quero o brilho roxo sem texto no Ingrediente que falta, inclusive num Poder na Mão e numa Doutrina na tela de escolha, para a pista aparecer onde eu decido.
31. Como jogador que já descobriu a Fusão, quero a dica com o nome da Lendária na carta e na opção de Doutrina, para repetir a combinação de propósito.
32. Como jogador, quero que as Lendárias novas no Tabuleiro tenham o tom roxo e a fita com o nome, como as antigas.

### Códice e Crônicas

33. Como jogador, quero uma aba Crônicas no Conselho, para o Códice e as Façanhas não lotarem a tela de Casa, Brasão e Relíquias.
34. Como jogador, quero ver no Códice os 12 espaços de Fusão, para saber quantas existem.
35. Como jogador, quero que a Fusão descoberta mostre a carta, os Ingredientes e o efeito, para consultar a receita antes da run.
36. Como jogador, quero que a Fusão não descoberta apareça como silhueta com "?", sem pista, para a descoberta continuar sendo minha.
37. Como jogador, quero ver a contagem "descobertas de 12", para ter um objetivo de longo prazo.
38. Como jogador com Perfil antigo, quero que as Fusões que já descobri apareçam no Códice, para não perder o que fiz.

### Cartas que multiplicam

39. Como jogador, quero a Melhoria Arsenal, que multiplica o dano das construções na Cruz, para um Lote bem posicionado valer mais que vários bônus somados.
40. Como jogador, quero que dois multiplicadores se multipliquem entre si, para empilhar ser uma estratégia.
41. Como jogador, quero que os bônus somados entrem na conta antes dos multiplicadores, para a ordem ser sempre a mesma e eu conseguir prever o resultado.
42. Como jogador, quero o Decreto Grande obra, que faz os bônus de todas as Melhorias valerem mais, para um Tabuleiro cheio de Melhorias virar uma build.
43. Como jogador, quero ver na Ficha os multiplicadores separados dos bônus somados, com a origem de cada um, para entender de onde vem o número.

### Cartas que copiam

44. Como jogador, quero a Melhoria Espelho, que repete a Melhoria do Lote à esquerda, para a posição no Tabuleiro virar um quebra-cabeça.
45. Como jogador, quero que o Espelho use o formato da Melhoria copiada a partir da própria posição, para a cópia alcançar Lotes que a original não alcança.
46. Como jogador, quero que o Espelho se atualize quando eu movo, jogo ou transformo algo à esquerda dele, para o que vejo ser sempre o que vale.
47. Como jogador, quero que o Espelho sem Melhoria à esquerda não faça nada e mostre isso na Ficha, para eu entender por que ele está apagado.
48. Como jogador, quero que um Espelho copie outro Espelho, para montar uma fileira que repete a mesma Melhoria.
49. Como jogador, quero que o Espelho copie uma Melhoria Lendária, para a combinação mais absurda ser permitida.
50. Como jogador, quero ver a área copiada destacada ao posicionar o Espelho, para escolher o Lote sabendo o efeito.
51. Como jogador, quero que o Espelho só apareça na Mão quando eu tenho uma Melhoria no Tabuleiro, para nunca receber uma carta inútil.
52. Como jogador, quero a Dádiva Cópia régia, que me dá uma cópia de um Decreto ativo à minha escolha, para dobrar o Decreto que sustenta a minha build.
53. Como jogador, quero que a Cópia régia só apareça quando eu tenho um Decreto, para ela nunca vir sem uso.

### Cartas que crescem

54. Como jogador, quero o Decreto Crônica de guerra, que dá dano permanente a cada Onda eliminada sem Vazamento, para jogar limpo render para a run inteira.
55. Como jogador, quero a Melhoria Arena, que dá dano permanente às construções na Cruz a cada 10 abates delas, para investir cedo num canto do Tabuleiro.
56. Como jogador, quero o Decreto Banco real, que aumenta a renda fixa a cada Espólio em que os Juros batem o teto, para a build de Ouro ter uma carta que cresce.
57. Como jogador, quero que nenhuma dessas cartas tenha teto de valor, para a run longa virar um número absurdo.
58. Como jogador, quero ver na Ficha quanto a carta já acumulou, para acompanhar o crescimento.
59. Como jogador, quero que o valor acumulado valha a run inteira, para a carta comprada cedo render mais.
60. Como jogador, quero que cópias repetidas do mesmo Decreto cresçam juntas, para acumular Decretos continuar valendo a pena.
61. Como jogador, quero que mover a Arena leve o valor acumulado com ela, para reposicionar não custar o progresso.

### Façanhas

62. Como jogador, quero ver na tela final o maior golpe, a maior cadeia e o maior ouro num Espólio da run, para a run ter uma história além do dia em que acabou.
63. Como jogador, quero que a linha da Façanha que bati apareça destacada, para saber na hora que fiz algo que nunca tinha feito.
64. Como jogador, quero as Façanhas guardadas no Perfil e mostradas na aba Crônicas, para ter um recorde para perseguir.
65. Como jogador, quero que o maior golpe conte acertos de tropa, Torre e Poder, e não a Exaustão, para o recorde ser mérito da build.
66. Como jogador, quero que a maior cadeia conte todos os abates encadeados a partir de um único abate, mesmo que levem vários quadros, para o teto de reações por quadro não cortar o meu recorde.
67. Como jogador, quero uma tabela só de Façanhas, em qualquer Brasão, para o recorde ser simples.
68. Como jogador com Perfil antigo, quero que ele continue abrindo, com as Façanhas zeradas, para não perder Relíquias, Casas e Fusões.
69. Como jogador, quero que as Façanhas sejam gravadas no mesmo momento do recorde de dia, para as duas coisas seguirem a mesma regra.

### Bot e balanceamento

70. Como desenvolvedor, quero que as três políticas do bot escolham Doutrina, para as runs simuladas passarem pelos níveis 5 e 8.
71. Como desenvolvedor, quero no relatório a taxa de escolha de cada Doutrina, para ver qual caminho o bot pega e qual vence mais.
72. Como desenvolvedor, quero que a mesma seed com a mesma política continue dando a mesma run, para comparar relatórios.
73. Como desenvolvedor, quero um ticket final que rode o bot contra a linha de base da v8 e ajuste só o conteúdo novo, para as Ondas e os Chefes ficarem como estão.
74. Como desenvolvedor, quero uma demo de captura para cada tela nova, para conferir o visual sem jogar até lá.

## Implementation Decisions

### Doutrina e Ápice

- A construção passa a guardar a Doutrina escolhida, opcional, ao lado da Especialização e da Lendária. O Ápice não é guardado: vale quando a construção tem Doutrina e nível 8 ou mais.
- A Doutrina é um tipo novo, com 30 valores, cada um ligado a uma Especialização. Uma função pura devolve as 2 Doutrinas de uma Especialização; outras devolvem nome, texto e texto do Ápice.
- O assunto `board` ganha um módulo de Doutrinas, vizinho dos de Especializações e Aprimoramentos, com as regras puras: quem espera Doutrina (nível 5 ou mais, com Especialização, sem Doutrina), qual é a próxima pendente e a aplicação da escolha.
- A escolha de Doutrina entra por último na fila de escolhas do Planejamento. Uma escolha fora da vez é recusada, como hoje.
- Pagar um nível numa construção com Doutrina pendente é recusado pela mesma regra que hoje recusa com Aprimoramento ou Especialização pendente.
- Os níveis 5 e 8 não têm preço próprio: seguem a curva atual de preço por nível.
- Os números de cada Doutrina e de cada Ápice ficam numa estrutura de balanceamento própria, como a das Especializações.
- Os efeitos na Batalha moram no assunto `units`, lidos da construção de origem da tropa ou da Torre, do mesmo jeito que as Especializações.
- Efeitos novos de controle e o que o Chefe ignora:
  - **Atordoado** (Impacto): o inimigo não anda nem ataca pelo tempo do efeito. Um novo atordoamento renova o tempo, sem somar.
  - **Empurrão** (Estocada): desloca o inimigo para leste, sem sair do campo.
  - **Abate limpo**: mata o inimigo atingido abaixo do limiar de vida.
  - O Chefe é imune a atordoamento, empurrão e Abate limpo. A escolta e os Reforços não são.
- "Dano de todas as fontes" (Fornalha, Alarme) inclui tropas, Torres, Torreão, Poderes e explosões.
- A autoria dos abates segue a regra única que já existe: o abate causado por um efeito de Doutrina é do Esquadrão ou da Torre que o disparou.
- As reações em cadeia novas (Brasa, Estopim, Ricochete) respeitam o teto de reações em cadeia por quadro.
- Quem morre de Exaustão não dispara efeito de Doutrina, como já acontece com os outros efeitos de morte.
- A tela de escolha recebe a Doutrina como uma quarta origem de opções, e a carta de cada Especialização passa a listar as duas Doutrinas dela.
- O painel da construção ganha a árvore: Aprimoramento, Especialização, as duas Doutrinas e o Ápice, com o caminho percorrido aceso e o nível de cada marco.

### Fusões e Códice

- As Fusões passam a ser 12. O Ingrediente ganha dois casos novos: Poder (presente quando ocupa um espaço de Poder) e Doutrina (presente quando alguma construção do Tabuleiro tem aquela Doutrina).
- A verificação de Ingredientes passa a receber também os Poderes do jogador.
- A Fusão que pede uma construção com Doutrina transforma essa construção; só os Lotes com aquela Doutrina são destacados.
- Um Lote que já tem Lendária não é destacado nem aceita outra transformação.
- O Ingrediente transformado continua contando pelo seu tipo original em outras Fusões.
- O Poder usado como Ingrediente continua no espaço dele depois da Fusão, como os Decretos.
- A dica de Fusão passa a valer para a carta de Poder na Mão e para a opção de Doutrina na tela de escolha, com as mesmas duas formas: brilho sem texto antes da descoberta, texto depois.
- O Perfil já guarda as Fusões descobertas; as 7 novas só ganham chave de texto. Uma chave desconhecida num Perfil é ignorada.
- O Conselho ganha abas: a atual, com Casa, Brasão e Relíquias, e Crônicas, com o Códice e as Façanhas. "Começar" fica visível nas duas.
- O Códice lê o catálogo de Fusões e o Perfil, sem estado próprio.
- A Cidadela dobra o Esquadrão das construções na área depois de todos os outros bônus de tropa, dentro do teto de tropas vivas.

### Cartas que multiplicam, copiam e crescem

- Segue o [ADR 0002](../../docs/adr/0002-multiplicadores-sem-teto.md): nenhuma das sete cartas tem teto de valor.
- O cálculo de atributos de uma construção passa a ter duas camadas: a soma atual dos bônus e, depois, um multiplicador por atributo, produto de todos os multiplicadores que alcançam o Lote. A Ficha mostra as duas camadas separadas.
- **Arsenal**: multiplicador de dano na Cruz. Dois Arsenais sobre o mesmo Lote multiplicam entre si.
- **Grande obra**: multiplica a parte da soma que vem de Melhorias, nos atributos percentuais. Não mexe em contagens inteiras (tropas a mais, retornos do Cemitério) nem em outros multiplicadores. Cópias do Decreto multiplicam entre si.
- **Espelho**: uma função pura resolve a Melhoria efetiva de um Lote andando para a esquerda até achar uma Melhoria que não seja Espelho, a borda ou um Lote sem Melhoria. Todo o cálculo de Área de influência passa a usar a Melhoria efetiva. O Espelho não conta como Ingrediente de Fusão.
- **Cópia régia**: abre a tela de escolha com os Decretos ativos, sem repetir cópias, e soma uma cópia do escolhido.
- **Crescimento**: o estado da run ganha os acumulados. O da Crônica de guerra e o do Banco real ficam junto dos Decretos; o da Arena fica no Lote dela e acompanha a carta quando ela é movida.
- A Arena conta os abates pela autoria que já existe, e os Troféus fazem cada abate contar em dobro também para ela.
- Uma Onda eliminada pela Exaustão dos dois lados conta como eliminada sem Vazamento para a Crônica de guerra.
- As sete cartas são Raras. Arena entra no Arquétipo de Abate e Banco real no de Ouro; as outras não têm Arquétipo.
- Espelho e Cópia régia entram na regra de cartas inúteis: só são sorteadas com uma Melhoria no Tabuleiro e com um Decreto ativo, respectivamente.

### Façanhas

- A run ganha um registro das três Façanhas, atualizado durante a Batalha e no Espólio.
- O Perfil ganha três campos, com chaves novas no arquivo. Chave ausente vale zero; a versão do Perfil não muda.
- As Façanhas são gravadas no mesmo ponto em que o recorde de dia é gravado, no fim de verdade da run.
- **Maior golpe**: o dano de um acerto depois das reduções e do Escudo, sem cortar pelo que restava de vida do alvo. Só acertos do lado do jogador.
- **Maior cadeia**: cada abate que não nasce de uma reação abre uma cadeia; os abates causados por reação herdam a cadeia de quem os causou. O valor é o número de abates da maior cadeia.
- **Mais ouro num Espólio**: o total de ouro pago num Espólio, somando todas as fontes.
- As telas finais mostram as três linhas com o valor da run e destacam as que superaram o Perfil.

### Bot

- A política ganha a escolha de Doutrina: a aleatória sorteia; a gulosa e a poupadora pegam a primeira opção.
- O relatório ganha a taxa de escolha de cada Doutrina e a taxa de vitória das runs que a escolheram.
- O bot não muda a forma de comprar níveis, cartas e Obras.

### Balanceamento

- Ondas, Chefes, Traços, Relíquias, Brasões, Tributo e as cartas antigas não mudam de número.
- O conteúdo novo entra com números de primeira estimativa. O último ticket roda o bot contra `.scratch/v8/relatorio-final.txt`, salva `.scratch/v9/baseline.txt` e `.scratch/v9/relatorio-final.txt`, e ajusta preço, Raridade, peso de sorteio e números das Doutrinas.
- Nenhum ajuste cria teto de valor nas sete cartas do ADR 0002.

### Documentação

- Cada ticket move a sua parte da seção 11 do GDD para a seção definitiva e tira os termos da seção "Planejado" do glossário.
- O ticket da Doutrina atualiza a definição de Nível no glossário.
- A lista de demos do `CLAUDE.md` ganha as demos novas.

## Testing Decisions

- **Um bom teste** verifica o que se vê no jogo ou o resultado de uma regra pura, sem depender de nomes de sistemas.
- **Camada principal, cenários no `Sim`** (a mesma das versões anteriores, sem criar outra):
  - pagar o nível 5 de uma construção com Especialização abre a escolha de Doutrina e bloqueia a Batalha; escolher libera;
  - a construção com Doutrina pendente recusa subir de nível; Mercado e Alojamento nunca abrem a escolha;
  - com Especialização e Doutrina pendentes em construções diferentes, a Especialização vem antes;
  - ao chegar ao nível 8, o efeito da Doutrina fica mais forte, sem tela de escolha;
  - um cenário por Doutrina mostra o efeito na Batalha (o inimigo morto queimando passa a queimadura; o guerreiro luta depois de chegar a zero; o inimigo atingido pela carga não ataca; o Chefe não é atordoado, empurrado nem morto pelo Abate limpo);
  - reunir os Ingredientes de cada Fusão nova traz a Lendária na Mão seguinte, e jogá-la transforma o Ingrediente; um Poder e uma Doutrina contam como Ingredientes;
  - um Lote já Lendário não aceita a segunda Lendária, e outro Lote do mesmo tipo aceita;
  - a Fusão descoberta numa run aparece no Perfil ao fim dela;
  - dois Arsenais sobre o mesmo Quartel multiplicam o dano das tropas entre si, depois dos bônus somados;
  - o Espelho à direita de uma Forja dá o bônus da Forja na própria Cruz; sem nada à esquerda, não dá nada; mover a Forja muda o efeito do Espelho;
  - uma fileira Forja, Espelho, Espelho aplica a Forja três vezes;
  - a Cópia régia soma uma cópia do Decreto escolhido;
  - a Crônica de guerra cresce numa Onda eliminada sem Vazamento e não cresce com Vazamento; a Arena cresce a cada 10 abates das construções na Cruz e mantém o valor ao ser movida; o Banco real cresce quando os Juros batem o teto;
  - a run que supera uma Façanha a grava no Perfil ao terminar, e a que não supera não mexe nela; a Exaustão não conta como golpe.
- **Camada secundária, funções puras**: as 2 Doutrinas de cada Especialização; quem espera Doutrina e a ordem das escolhas pendentes; Ingredientes presentes e faltantes com Poder e Doutrina; Lotes transformáveis; a Melhoria efetiva de um Lote com Espelhos em fila e na borda; a conta de soma e multiplicação; o crescimento de cada carta; a contagem de cadeias; a leitura e a escrita do Perfil com e sem as chaves novas; as escolhas do bot em estados montados à mão.
- **Prior art**: os testes de Especialização e de Aprimoramento em `board`, os de Fusão e de dica em `cards`, os de Área de influência e da Ficha, os de autoria do abate e do Golpe de misericórdia em `units`, os do Perfil e do recorde em `meta` e os testes puros da política do bot.
- **Testes atuais** que fixam o total de 5 Fusões, a lista de Ingredientes e os níveis 4+ só com atributo são atualizados junto da regra.
- **Visual**: demos de captura para a escolha de Doutrina, a tela de Especialização com as Doutrinas embaixo, o painel com a árvore de uma construção de nível 8, a aba Crônicas com Fusões descobertas e silhuetas, o Tabuleiro com Espelhos e a Ficha em duas camadas, e a tela final com uma Façanha batida. A demo `horde` confere o FPS com a Bastilha e as Lanças do horizonte contra 250 inimigos.

## Out of Scope

- Selos, Audiência, Demolição e Maestria de Casa: ficam para a v10 (seção 12 do GDD).
- Doutrina para Mercado e Alojamento.
- Escolha no nível 8: o Ápice é fixo.
- Marcos depois do nível 8.
- Árvore permanente entre runs e qualquer atributo comprado fora da run ([ADR 0003](../../docs/adr/0003-progresso-entre-runs-so-variedade.md)).
- Relíquias, Traços, inimigos e Chefes novos.
- Mudança nos tetos das cartas antigas (Sede de sangue, Mercenários, Soldo).
- Pista no Códice para Fusões não descobertas.
- Façanhas separadas por Brasão ou por Casa.
- Som e música.

## Further Notes

- **Conteúdo**: as tabelas da seção 11 do GDD (30 Doutrinas com Ápice, 7 Fusões, 7 cartas) são proposta revisável. Uma linha riscada ou trocada lá vale mais que esta spec.
- **Ordem sugerida**: Doutrina e Ápice primeiro, porque duas Fusões dependem de Doutrinas; a camada de multiplicadores antes do Espelho e do Arsenal; o bot e o balanceamento por último.
- **Volume**: as 30 Doutrinas cabem melhor em vários tickets, um por construção, depois de um ticket que entrega a regra, a tela e a árvore com uma construção só.
- **Desempenho**: Bastilha, Lanças do horizonte, Brasa e Estopim multiplicam acertos por quadro. O teto de reações em cadeia por quadro continua sendo o único limite, e a demo `horde` é a medida.
- **Decisões tomadas nesta spec, fora do grilling**: imunidade do Chefe a atordoamento, empurrão e Abate limpo; o maior golpe conta o dano além da vida que restava; o Ingrediente transformado continua contando em outras Fusões; a Grande obra não multiplica contagens inteiras nem outros multiplicadores.
- **Correções depois da exploração do código**:
  - Não existia estado de queimadura: o dano de fogo era só instantâneo. Entra a marca **Em chamas**, sem dano próprio, para as cartas antigas não mudarem; Brasa, Estopim, Chão em chamas e Inferno foram reescritas no GDD em cima dela.
  - Não existia um ponto único de dano. O ticket 00 é um prefactor que cria esse ponto, e bloqueia os tickets 01 e 14.
  - A Torre já mira Corredores e Sitiantes primeiro; a Sentinela passou a dar alcance e dano dobrado em Corredores.
  - Os efeitos das Especializações moram no assunto `board`, e as Doutrinas seguem o mesmo lugar, não `units`.
  - A Doutrina é a quinta origem da tela de escolha, não a quarta.
  - Melhoria não tem "Mover": só troca de Lote quando uma construção é movida para cima dela. O Espelho e a Arena acompanham essa troca.
  - A cadeia da Façanha começa num gatilho (abate, morte de tropa com Morte explosiva ou Escudo quebrado com Retribuição), não só num abate.
  - Nada desfaz a oferta de uma Lendária hoje, e isso continua assim com Poder como Ingrediente.
- **Sessões paralelas**: o checkout principal fica na `main`; a integração da v9 acontece num worktree próprio.
