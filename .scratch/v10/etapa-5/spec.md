# Spec v10, etapa 5: Embargo e Arca

**Status:** ready-for-agent

**Precisa de:** etapa 4 (fila de escolhas).

## Problem Statement

- **A elite só é uma Onda maior.** O jogador não precisa mudar nada para enfrentá-la.
- **O prêmio da elite é sempre o mesmo.** O Decreto é bom, mas não surpreende.

## Solution

1. **Embargo**: a elite e os Chefes do Reinado proíbem algo naquele dia, anunciado antes para dar tempo de se preparar.
2. **Arca**: vencê-los dá, além do Decreto, níveis grátis em construções sorteadas.

As regras estão em "Embargo e Arca" e "Calendário da run", na seção 12 do `docs/GDD.md`.

## User Stories

### Embargo

1. Como jogador, quero saber do Embargo 2 dias antes, para ajustar o Tabuleiro.
2. Como jogador, quero ver o Embargo na prévia da Onda até o dia chegar.
3. Como jogador, quero que ele sempre me atinja no dia do anúncio, para nunca ser um aviso vazio.
4. Como jogador, quero poder escapar dele me preparando, para a preparação valer.
5. Como jogador, quero que os Embargos não se repitam até todos saírem.
6. Como jogador, quero ver apagado no Tabuleiro o que não vai lutar, para não descobrir na Batalha.
7. Como jogador, quero ver o motivo ao tentar usar um Poder ou jogar uma carta proibida.
8. Como jogador, quero que a proibição acabe naquele dia.
9. Como jogador, quero que a revanche não tenha Embargo, para uma derrota não virar duas.

### Arca

10. Como jogador, quero uma Arca ao vencer a elite, para o risco ter um prêmio que surpreende.
11. Como jogador, quero uma abertura com brilho e suspense, para ser um momento da run.
12. Como jogador, quero que ela possa passar do nível 3, para uma construção pronta ainda crescer.
13. Como jogador, quero recusar o nível de uma construção, para proteger a Milícia ou guardar uma escolha.
14. Como jogador, quero que os níveis abram as escolhas normais.
15. Como jogador, quero ver a Arca prometida na carta do Espólio.

### Bot

16. Como desenvolvedor, quero no relatório a vitória das Batalhas com cada Embargo.
17. Como desenvolvedor, quero quantos níveis as Arcas deram.

## Implementation Decisions

### Embargo

- O Embargo do próximo dia marcado fica no estado da run: sorteado no Planejamento do anúncio e guardado até a Batalha dele. O registro dos que já saíram evita repetição.
- Uma função pura diz quais Embargos atingem o jogador, lendo Tabuleiro, Poderes e fontes de cura. "Portões fechados" sempre serve, então nunca falta opção.
- Fonte de cura é tudo o que cura tropas durante a Batalha: monges, Altar, Cura divina, Mártires, a Catedral e as Especializações e Doutrinas que curam, inclusive a do Quartel que cura com o próprio dano. A recuperação do castelo no Espólio, da Casa da Fé, não conta e não é cortada.
- **Na elite**, ocupa o lugar do Traço sorteado. **No Chefe do Reinado**, soma aos Traços permanentes. A Paz e os outros Pactos não mexem nele.
- Cada Embargo age num ponto só:
  - Flanco fechado, Um de cada e Torres mudas entram na formação dos Esquadrões e nas Torres;
  - Silêncio recusa o uso de Poder;
  - Jejum usa a trava de cura da Exaustão, que passa a ser só de cura e a aceitar os dois motivos (Exaustão e Jejum), num ponto único por onde passa toda cura de unidade. O começo da Exaustão, com o aviso, e o silêncio do Profeta leem a própria Exaustão, não a trava: no dia do Jejum os dois continuam como nos outros dias. Sem cura, também não nasce Escudo;
  - Portões fechados recusa jogar carta no Planejamento do dia, da Mão e da Reserva. Níveis, Obras, mover, demolir e trocar a Mão continuam livres.
- **Um de cada**: no empate de nível, vale a construção mais antiga.
- O atraso do Segundo amanhecer leva junto o Embargo já anunciado.

### Arca

- O resultado da Batalha decide a Arca pela mesma regra da escolha de Decreto pós-elite. No Reinado, vale para todo Chefe depois do primeiro, inclusive na revanche.
- As construções e a quantidade são sorteadas ao abrir, não ao vencer, para valer o Tabuleiro daquele momento.
- A Arca entra na fila depois do Decreto e bloqueia o Planejamento até a confirmação.
- O nível usa a mesma função do nível comprado, sem somar ao ouro pago no Lote.
- A Arca usa a revelação da Lendária, em dourado. Com o jogo acelerado, a abertura segue a velocidade normal.

### Bot, capturas e documentação

- O bot aceita todos os níveis e não se prepara para o Embargo.
- Demos novas: `embargo-notice` (prévia com o anúncio), `embargo` (Batalha com o Flanco fechado e o Tabuleiro marcado) e `ark` (cinco construções reveladas).
- Cada ticket move a sua parte do GDD e do glossário para a forma definitiva.

## Testing Decisions

- **Um bom teste** verifica o que se vê no jogo ou o resultado de uma regra pura.
- **Cenários no `Sim`**:
  - o Embargo da elite do dia 5 aparece no Planejamento do dia 3 e não muda se o jogador escapar;
  - um cenário por Embargo mostra a proibição no dia e o fim dela no seguinte;
  - o primeiro Chefe e a revanche não têm Embargo;
  - vencer a elite abre o Decreto e depois a Arca; com Vazamento, nenhum dos dois;
  - a Arca sobe uma construção de nível 4 para o 5 e abre a Doutrina;
  - recusar um nível deixa aquela construção como estava;
  - com menos construções que o sorteado, cada uma sobe uma vez;
  - demolir depois de uma Arca não devolve ouro pelo nível grátis.
- **Funções puras**: Embargos possíveis por estado, sorteio sem repetição, quantidade da Arca, quem luta com força total.
- **Prior art**: os testes da escolha de Decreto pós-elite, do anúncio de Chefe, dos Traços e dos níveis.

## Out of Scope

- Embargo no primeiro Chefe.
- Escolher entre dois Embargos.
- Arca que dá carta, Decreto ou ouro.

## Further Notes

- **Ordem sugerida**: anúncio e prévia com Silêncio e Portões fechados; os quatro que agem na luta; Arca; tela e festa; medição.
- **Equilíbrio**: o Embargo tira um Traço da elite e a Arca dá níveis. O bot não se prepara, então a medição mostra o pior caso do Embargo.
- **Medição e duração**: a tabela "Dificuldade" do GDD e uma run cronometrada por uma pessoa.
- **Decisões tomadas nesta spec, fora do grilling**: a lista de fontes de cura; o que Portões fechados deixa livre; a Arca na revanche vencida; o desempate por antiguidade no Um de cada, igual ao dos Primogênitos.
