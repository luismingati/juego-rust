# Spec v6: Batalha em escala (Formação, Grito e IA simples)

**Status:** ready-for-agent

## Problem Statement

A IA de Batalha da v4 ficou complexa demais para o que o jogo precisa e quebra de formas difíceis de prever. No teste da v0.2, os lanceiros entram em loop diante dos arqueiros inimigos: o arqueiro recua atirando, o lanceiro o persegue até sair da sua faixa (Zona de interceptação, contorno pelas pontas, posição na formação) e volta, e nunca chega a bater. São muitas regras se sobrepondo: Zona de interceptação, socorro da Retaguarda, contorno pelas pontas, divisão da frente entre Investidas, linha inimiga por Investida, empurrão por Peso e Linha de reunião dinâmica.

Além disso, a Batalha não tem a cara de "dois exércitos se enfrentando". A Onda chega em Investidas (5, depois 5, depois 3), e a luta vira uma sequência de pequenos encontros. O jogo quer crescer para builds com centenas ou milhares de unidades de cada lado, e a IA atual, que compara cada unidade com todas as outras várias vezes por passo, não aguenta essa escala.

## Solution

A Batalha passa a ser um confronto de dois exércitos inteiros, com um ritual claro e uma IA simples:

1. **Formação**: a Onda entra inteira pela direita, e as tropas saem da esquerda. Os dois exércitos se posicionam frente a frente dos lados da **Linha central**, com 3 tiles entre as Linhas de frente. Guerreiros e lanceiros ficam na frente; arqueiros e monges ficam atrás, à distância dada pelo range de cada um. Ninguém ataca durante a Formação, nem as torres.
2. **Grito**: quando todos estão formados (ou no máximo 8 s depois do início da Batalha), aparece "Ao ataque!" na tela e a luta é liberada.
3. **Luta**: cada unidade mira o inimigo mais próximo, anda até o seu range e bate. O arqueiro não recua. O monge cura o ferido mais próximo. O Corredor corre para o Castelo, e o Sitiante e o chefe vão à construção mais próxima. As unidades só se afastam o suficiente para não se sobrepor.

Toda a IA tática da v4 sai do código. O motor passa a aguentar 500 contra 500 a cerca de 60 fps em release, e a leitura visual continua limpa nessa escala.

## User Stories

1. Como jogador, quero que a Onda inteira entre pela direita de uma vez, para ver o tamanho do exército que vou enfrentar.
2. Como jogador, quero que minhas tropas saiam dos Lotes e marchem para a esquerda da Linha central, para ver meu exército se reunir.
3. Como jogador, quero que os dois exércitos formem frente a frente com um espaço de 3 tiles entre as frentes, para a Batalha começar com cara de confronto, não de cara a cara.
4. Como jogador, quero que a Linha central fique sempre no mesmo lugar do campo, para eu saber onde o choque vai acontecer.
5. Como jogador, quero que um exército maior cresça para trás e para os lados, nunca para a frente, para o espaço entre as frentes ficar sempre igual.
6. Como jogador, quero que guerreiros e lanceiros formem a Linha de frente, para os mais resistentes receberem o choque.
7. Como jogador, quero que arqueiros e monges fiquem atrás, a uma distância proporcional ao range de cada um, para a Retaguarda ficar protegida e no alcance certo.
8. Como jogador, quero que os inimigos formem com a mesma regra, para os dois lados serem legíveis da mesma forma.
9. Como jogador, quero que cada tipo forme colunas verticais centralizadas na altura do campo, abrindo uma nova coluna atrás quando a atual enche, para a formação ficar organizada mesmo com centenas de unidades.
10. Como jogador, quero que ninguém ataque durante a Formação, nem as torres, para a Batalha só começar de verdade no Grito.
11. Como jogador, quero ver um Grito ("Ao ataque!") quando os dois exércitos estiverem formados, para sentir a largada da luta.
12. Como jogador, quero que o Grito venha no máximo 8 s depois do início da Batalha, para um retardatário não travar tudo.
13. Como jogador, quero que quem não chegou à posição a tempo entre na luta de onde estiver, para ninguém ficar parado.
14. Como jogador, quero que, depois do Grito, cada unidade vá até o inimigo mais próximo e bata, para a luta ser direta e fácil de ler.
15. Como jogador, quero que meus lanceiros alcancem e matem os arqueiros inimigos, sem vai-e-volta, para minhas tropas nunca ficarem em loop.
16. Como jogador, quero que os arqueiros parem no range e atirem sem recuar, para a Retaguarda não fugir da luta.
17. Como jogador, quero que o arqueiro alcançado continue atirando no inimigo mais próximo, para ele não travar quando a frente cai.
18. Como jogador, quero que o monge cure o ferido mais próximo, para as tropas durarem mais.
19. Como jogador, quero que o monge sem ninguém ferido acompanhe a Linha de frente aliada mais próxima à distância do seu range, para estar perto quando alguém se ferir.
20. Como jogador, quero que o monge alcançado por um inimigo não fuja, para o comportamento dele ser simples e previsível.
21. Como jogador, quero que os Corredores formem nas pontas de cima e de baixo do bloco inimigo, para vê-los antes do Grito.
22. Como jogador, quero que, no Grito, os Corredores corram para o Castelo contornando as tropas, para eu ter que defender com torres e escolhas.
23. Como jogador, quero que os Sitiantes formem com os comuns, mas, depois do Grito, mirem a construção mais próxima, para as Facções continuarem diferentes.
24. Como jogador, quero que o chefe forme no centro da primeira fila inimiga e, no Grito, vá à construção mais próxima, para ele ser o centro da última Batalha.
25. Como jogador, quero que minhas tropas batam no chefe quando o alcançarem, para eu poder pará-lo.
26. Como jogador, quero que as torres atirem só depois do Grito, mirando Corredor, depois Sitiante, depois o mais próximo, para a prioridade atual continuar valendo.
27. Como jogador, quero que as unidades não se sobreponham, sem empurrão de verdade, para o bloco ficar legível.
28. Como jogador, quero que unidades em combate fiquem paradas batendo e quem chega atrás se acomode ao lado, para o choque não tremer.
29. Como jogador, quero que tropas criadas durante a Batalha (Poderes, Legião dos Mártires, teclas de debug) entrem direto na luta, sem formar, para elas ajudarem na hora.
30. Como jogador, quero que a Batalha acabe quando um dos lados for eliminado, com Vazamento se sobrarem inimigos, como hoje.
31. Como jogador, quero que a Guarda real faça os guerreiros receberem 35% menos dano, para ela continuar sendo a opção "parede que não cai" do Quartel.
32. Como jogador, quero que a Muralha de escudos faça os guerreiros receberem 50% menos dano de arqueiros, para ela ser um escudo contra flechas diferente da Guarda real.
33. Como jogador, quero que os textos da Guarda real e da Muralha de escudos descrevam o novo efeito, para eu entender o que estou escolhendo.
34. Como jogador, quero que o Brasão III dê +25% de unidades na Onda, já que as entradas extras deixam de existir.
35. Como jogador, quero que a prévia da Onda não fale mais em entradas, para não prometer algo que não existe.
36. Como jogador, quero que a barra de vida só apareça em quem está ferido, para a tela não virar um mar de barras com centenas de unidades.
37. Como jogador, quero que os números de dano e os efeitos de impacto fiquem limitados a uns 30 ao mesmo tempo, com prioridade para críticos e golpes grandes, para a tela continuar legível.
38. Como jogador, quero que a Batalha rode a cerca de 60 fps com 500 unidades de cada lado em release, para builds grandes serem jogáveis.
39. Como desenvolvedor, quero uma demo `horde` com 500 contra 500 e o FPS na tela, para conferir o desempenho a olho.
40. Como desenvolvedor, quero uma demo `charge` com os dois exércitos formados um instante antes do Grito, para conferir a Formação numa captura.
41. Como desenvolvedor, quero que o código da IA tática da v4 seja apagado, não desligado, para a base ficar menor e sem regras mortas.
42. Como desenvolvedor, quero que as demos `wall`, `clash` e `fronts` saiam, junto com os testes das regras removidas, para não testar comportamento que não existe mais.
43. Como desenvolvedor, quero que a busca de vizinhos use uma grade espacial, para o custo por unidade não crescer com o tamanho do exército.
44. Como desenvolvedor, quero que o glossário use Formação, Linha central e Grito e não tenha mais Investida, Zona de interceptação, Peso e Linha de reunião, para o código e a conversa falarem a mesma língua.

## Implementation Decisions

- **Fases da Batalha**: a Batalha ganha um estado interno com duas etapas, Formação e luta. O Grito é a transição: dispara quando todas as unidades vivas que formam (exceto as criadas depois do início) estão na sua posição, ou quando o tempo da Formação chega a 8 s. O tempo máximo fica no `Balance`.
- **Linha central**: é uma posição x fixa no campo, entre o Tabuleiro e a borda direita, no `Balance`. Cada lado forma a uma meia-distância dela (1,5 tile), o que dá 3 tiles entre as Linhas de frente.
- **Cálculo das posições da Formação**: é uma função pura que recebe as unidades de um lado (tipo, range e Papel), o lado, a Linha central e a altura útil do campo, e devolve a posição de cada unidade.
  - Ordem de profundidade: guerreiros, lanceiros, arqueiros, monges. A distância da Retaguarda até a frente é proporcional ao range.
  - Cada tipo forma colunas verticais centralizadas na altura; quando a coluna enche, abre outra logo atrás.
  - Os Corredores inimigos ficam nas pontas de cima e de baixo. O chefe fica no centro da primeira coluna.
  - A frente nunca avança além da meia-distância da Linha central.
- **Entrada da Onda**: a Onda entra inteira por um único ponto de entrada à direita. Saem as Investidas, o atraso entre elas e os pontos de entrada liberados por rodada. O plano da Onda vira uma lista única de unidades.
- **IA depois do Grito**: um único sistema de alvo para os dois lados, baseado no inimigo mais próximo dentro do campo inteiro.
  - Unidades comuns: alvo é o inimigo mais próximo. Andam até ficar no range e batem paradas. Trocam de alvo só quando o atual morre ou quando outro está claramente mais perto.
  - Arqueiros: mesma regra, sem recuo.
  - Monges: seguem o ferido mais próximo e curam. Sem ferido, ficam a uma distância de range da Linha de frente aliada mais próxima. Não fogem.
  - Corredor: alvo é o Castelo. Contorna as tropas pelo caminho mais curto e não para para lutar.
  - Sitiante e chefe: alvo é a construção mais próxima.
  - Torres: a prioridade atual (Corredor, Sitiante, mais próximo) continua, mas só depois do Grito.
- **Grade espacial**: um recurso reconstruído uma vez por passo, com as unidades vivas indexadas por célula. É usado pela busca do inimigo mais próximo, pela separação e pelos golpes em área (varredura do lanceiro, explosões). Nenhum sistema compara mais todas as unidades com todas.
- **Movimento**: depois do Grito, as unidades andam em linha reta até o alvo, desviando de construções pela grade do campo quando precisarem. O pathfinding por unidade só é usado quando há obstáculo no caminho, não a cada troca de alvo.
- **Separação**: cada unidade se afasta suavemente dos vizinhos (aliados e inimigos) que estão mais perto que o raio da unidade. Unidades batendo ficam paradas, e a separação as acomoda ao lado em vez de empurrá-las para trás. Sem empurrão por Peso.
- **Redução de dano**: o cálculo de dano ganha uma redução por tipo de atacante, aplicada ao receber o golpe.
  - A Guarda real dá 35% de redução contra tudo.
  - A Muralha de escudos dá 50% de redução contra arqueiros.
  - As duas se aplicam aos guerreiros do Quartel que as escolheu e se multiplicam se ambas valerem.
- **Brasão III**: troca "2ª entrada já na rodada 1" por "+25% de unidades na Onda". O valor fica no balanço dos Brasões, e o texto do Conselho muda junto.
- **O que sai do código**: Zona de interceptação, socorro e recuo da Retaguarda, contorno das sobras pelas pontas, divisão da frente entre Investidas, linha inimiga por Investida, empurrão por Peso (e o `Peso` das unidades), Linha de reunião e o ritmo do bloco inimigo. Os testes e as demos dessas regras saem junto, incluindo `wall`, `clash` e `fronts`. O `CLAUDE.md` deixa de listá-las.
- **Leitura em escala**: a barra de vida só existe enquanto a unidade está ferida. Os números de dano e os efeitos de impacto têm um limite de uns 30 ativos ao mesmo tempo, já existente no código, com prioridade para críticos e golpes grandes.
- **Grito na tela**: um texto "Ao ataque!" centralizado, que aparece e some em cerca de 1 s, com um leve tremor de câmera. Fica no assunto da Batalha, como view.
- **Demos**:
  - `charge` captura os dois exércitos formados um instante antes do Grito.
  - `horde` monta 500 contra 500 e mostra o FPS na tela.

## Testing Decisions

- **Bons testes verificam comportamento visível na Batalha**, não detalhes de implementação: onde as unidades ficam, quem bate em quem, quem morre e quando. Os testes não dependem de nomes de sistemas nem da ordem interna deles.
- **Camada principal: o `Sim`** (Batalha headless a 64 passos/s), como nos testes de Batalha da v4 e da v5. Cenários:
  - os dois exércitos formam frente a frente, com 3 tiles (±tolerância) entre as frentes e a Retaguarda atrás;
  - com mais unidades, a frente não avança além da posição de sempre;
  - nenhuma unidade nem torre causa dano antes do Grito;
  - o Grito sai quando todos estão formados, e aos 8 s se um retardatário não chegou;
  - regressão do loop: lanceiros aliados alcançam e matam arqueiros inimigos que estão atrás de uma frente;
  - o arqueiro não se afasta do inimigo que o alcança;
  - o monge cura o ferido mais próximo e não foge;
  - o Corredor chega ao Castelo, e o Sitiante e o chefe atacam uma construção;
  - as torres só atiram depois do Grito e preferem o Corredor;
  - tropas criadas durante a luta entram direto em combate;
  - a Guarda real e a Muralha de escudos reduzem o dano recebido no valor certo;
  - o Brasão III aumenta em 25% o número de unidades da Onda;
  - uma Batalha de 500 contra 500 termina dentro de um tempo de jogo razoável, sem travar (sem medir tempo real).
- **Camada secundária: funções puras com testes no próprio arquivo**:
  - posições da Formação: ordem por tipo, profundidade por range, colunas centralizadas, nova coluna atrás quando enche, Corredores nas pontas, chefe no centro;
  - escolha do inimigo mais próximo e troca de alvo;
  - consulta da grade espacial (vizinhos dentro de um raio);
  - separação entre vizinhos;
  - redução de dano por tipo de atacante;
  - regra do Grito (todos formados ou tempo máximo).
- **Prior art**: os testes de Batalha da v4 (formação da Linha de frente e choque de linhas) e os testes de Lendárias e Especializações da v5 usam o `Sim` do mesmo jeito.
- **Desempenho**: não é medido em teste. A demo `horde` em release é a conferência manual.

## Out of Scope

- Builds que geram muitas unidades (Esquadrões maiores, Cartas que multiplicam tropas, Ondas muito maiores): ficam para a versão seguinte, depois de ver o motor aguentando 500 contra 500.
- Rebalancear o resto do jogo para a nova Batalha, além dos efeitos que dependiam de Peso e do Brasão III.
- Câmera que enquadra exércitos muito grandes.
- Novos tipos de unidade ou novos Papéis.
- Marca visual de Corredor e Sitiante.

## Further Notes

- O bug do vai-e-volta dos lanceiros (v0.2) não é corrigido separadamente: some junto com o contorno pelas pontas, a Zona de interceptação e o recuo dos arqueiros. Mesmo assim, vira teste de regressão.
- O Brasão IV já dá "+% de orçamento" à Onda. Com o Brasão III dando "+25% de unidades", os dois se somam. Vale olhar no balanceamento depois se ficou forte demais.
- O glossário já foi atualizado nesta versão: saem Investida, Zona de interceptação, Peso e Linha de reunião; entram Formação, Linha central e Grito; o Choque de linhas passa a ser o encontro das frentes sem empurrão.
