# Spec: Reino de cartas com batalha automática

## Problema

O MVP em RTS funciona, mas é chato: a maior parte do tempo vai em tarefas mecânicas (mandar peão coletar, construir, posicionar tropas), e a decisão interessante, a carta, aparece uma vez por rodada e pesa pouco.

## Solução

O jogo passa a girar em torno das cartas:
- o jogador monta um Tabuleiro de construções ao lado do castelo com a Mão de cada rodada;
- assiste às tropas lutarem sozinhas;
- escolhe o próximo inimigo.

O design completo está em `docs/GDD.md` e os termos em `GLOSSARY.md`.

## Histórias de usuário

1. Como jogador, quero ver uma Mão de 3 cartas no início de cada rodada, para decidir o que comprar.
2. Como jogador, quero jogar uma carta de construção num Lote vazio clicando nela e depois no Lote, para montar meu reino.
3. Como jogador, quero ver o preço de cada carta e meu ouro, para planejar.
4. Como jogador, quero trocar a Mão pagando ouro, com preço crescente, quando nenhuma carta me serve.
5. Como jogador, quero começar a Batalha quando quiser com "Batalhar", sem cronômetro.
6. Como jogador, quero que cada construção de tropa gere seu Esquadrão no começo da Batalha, para ver minha build inteira lutando.
7. Como jogador, quero que as tropas avancem e lutem sozinhas, para assistir à estratégia funcionar.
8. Como jogador, quero acelerar a Batalha (1×/2×/4×), para não esperar.
9. Como jogador, quero usar Poderes durante a Batalha, para ter momentos de ação.
10. Como jogador, quero que perder todas as tropas cause Vazamento no castelo em vez de derrota imediata, para que uma rodada ruim não mate a run.
11. Como jogador, quero subir o nível de uma construção jogando a mesma carta em cima dela, para que cartas repetidas tenham valor.
12. Como jogador, quero escolher uma Especialização no nível 3, para decidir o rumo da build.
13. Como jogador, quero posicionar Melhorias com Áreas de influência e ver a área destacada, para que o Tabuleiro vire um quebra-cabeça.
14. Como jogador, quero Decretos que mudam regras (mortes explodem, mortos voltam, mortes dão dano), para descobrir combinações absurdas.
15. Como jogador, quero receber Juros por ouro guardado, para ter a tensão entre gastar e poupar.
16. Como jogador, quero ver no Espólio quanto ouro ganhei de cada fonte e o dano e os abates de cada construção, para entender o que funcionou.
17. Como jogador, quero escolher entre 2 facções para a próxima rodada, cada uma com prêmio, para controlar o risco.
18. Como jogador, quero mover uma construção de Lote pagando ouro, para corrigir o posicionamento.
19. Como jogador, quero expandir o Tabuleiro com uma carta, para ter mais espaço.
20. Como jogador, quero que o jogo não trave mesmo com combinações absurdas, para poder abusar delas.
21. Como jogador, quero vencer matando o chefe da rodada 15 e ver as estatísticas da run.

## Decisões de implementação

- **O que sai**:
  - peões, coleta, Fontes, madeira e carne, Manutenção e Fome;
  - abrigo, reparo e demolição;
  - construção livre com Fundação;
  - treino em fila e população;
  - seleção e ordens de tropas, selo de peões parados e barra de comando de construir/treinar.
- **O que fica e é reaproveitado**:
  - combate, tropas (guerreiro, lanceiro, arqueiro, monge), torre, projéteis e cura;
  - IA inimiga, ondas (orçamento, facções, elite, chefe), ouro por abate e `DamageScale`;
  - núcleo de raridade e contador de azar das cartas, e os Poderes;
  - máquina de estados da rodada (renomeada), pausa, kit de interface, telas finais, estatísticas e reinício;
  - harness `Sim` e o `Balance`.
- **Fases**: `RunPhase` passa a ter `Planning`, `Battle`, `Spoils`, `Victory` e `Defeat`.
- **Tabuleiro**:
  - resource `Board` com dimensões, Lotes e o conteúdo de cada Lote (construção com tipo e nível, ou Melhoria);
  - funções puras para coordenadas de Lote ↔ mundo e para as Áreas de influência;
  - o Tabuleiro fica à direita do castelo, e o campo de batalha à direita dele, com pelo menos 12 tiles de largura;
  - o mapa pode ser alargado.
- **Esquadrões**: no início da Batalha, cada construção de tropa gera N tropas ao lado do seu Lote. N e os atributos vêm do nível, das Melhorias na área e dos Decretos, por uma função pura `squad_for(board, lot, decrees, balance)`. No fim da Batalha, todas as tropas somem.
- **IA de Batalha**:
  - tropas aliadas avançam para o leste e atacam o inimigo mais próximo;
  - arqueiros e monges mantêm distância atrás da linha de frente;
  - reaproveitar `ai.rs` com um modo de Batalha, sem Posto nem Coleira.
- **Fim da Batalha**:
  - onda eliminada;
  - ou tropas eliminadas, com Vazamento igual a `vazamento(inimigos restantes)` aplicado ao castelo;
  - ou castelo em zero.
- **Cartas**:
  - o catálogo novo substitui o antigo, com tipos Construção, Melhoria, Decreto, Poder e Dádiva;
  - `deal_hand(rng, board, decrees, pity)` sorteia a Mão;
  - jogar uma carta é uma mensagem `PlayCard { card, lot: Option<Lot> }` validada por função pura (ouro, Lote livre, mesma construção para subir nível, área válida).
- **Limites anti-travamento**: teto de tropas aliadas vivas, e gatilhos de morte (explosão, ressurreição) processados com teto por quadro e sem recursão infinita.
- **Velocidade**: `Time<Virtual>` com multiplicador 1×/2×/4× durante a Batalha.
- **Ouro**:
  - no Espólio: `renda + abates + juros(ouro guardado)`;
  - Juros: +1 a cada 10 guardados, teto 5 (Usura aumenta o teto);
  - tudo em funções puras.

## Decisões de teste

- Testes de comportamento rodam no `Sim` sem janela, como antes, pela seam de mensagens (`PlayCard`, `StartBattle`, `ChooseFaction`, `UsePower`) e de estado.
- Funções puras com testes unitários: áreas de influência, `squad_for`, validação de jogada, Juros, Vazamento, sorteio da Mão com seed.
- Cada ticket entrega pelo menos um teste de simulação de ponta a ponta do comportamento que adiciona.
- Os testes do RTS que saem são apagados junto com o código.

## Fora do escopo

Tudo o que está em "Depois do MVP" no GDD: vários reis, relíquias, eventos, fusões, progressão entre runs, desafio diário, PvP, modo infinito, terrenos e som.
