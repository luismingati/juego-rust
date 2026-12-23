# Spec v10, etapa 1: Selos, Demolição, teto de tropas e cantos do Lote

**Status:** ready-for-agent

**Precisa de:** nada. É a base das outras etapas.

## Problem Statement

- **A mesma carta é sempre a mesma carta.** Um Quartel na Mão vale igual em toda run, e a decisão se repete.
- **O Tabuleiro só enche.** Um Lote mal usado no dia 2 fica mal usado para sempre, porque nada sai do Tabuleiro.
- **Tropa comprada se perde.** Passando de 80 tropas vivas, o que sobra some em silêncio, e os últimos Lotes pagam a conta.

## Solution

1. **Selos**: uma carta pode vir com um de cinco Selos, que mudam preço e efeito.
2. **Demolição**: o jogador libera um Lote e recebe metade do ouro de volta. Três cartas reagem a isso.
3. **Teto de 250 tropas**: o que não cabe vira Força extra, sem perder nada.
4. **Cantos do Lote**: cada informação ganha um lugar fixo no Tabuleiro.

As regras e os números estão em "Selos", "Demolição", "Teto de tropas vivas" e "Informação no Tabuleiro", na seção 12 do `docs/GDD.md`. A tabela do GDD é a fonte do conteúdo.

## User Stories

### Selos

1. Como jogador, quero que uma carta possa vir com um Selo, para a mesma carta pedir uma decisão diferente.
2. Como jogador, quero ver na carta o Selo, a regra dele e o preço já ajustado, para decidir sem fazer conta.
3. Como jogador, quero que o Selo só saia em cartas em que ele faz sentido, para nunca receber um Selo inútil.
4. Como jogador, quero que a construção mantenha o Selo ao mudar de Lote, para reorganizar sem perder nada.
5. Como jogador, quero que a carta guardada na Reserva mantenha o Selo, para guardar uma boa oferta.
6. Como jogador, quero que a Dourada renda ouro em cada Espólio, para trocar força por renda.
7. Como jogador, quero que a Gêmea faça o efeito valer duas vezes, para pagar mais por um Lote muito mais forte.
8. Como jogador, quero que a Torre Gêmea solte duas flechas em alvos diferentes, se houver, para ver o efeito na Batalha.
9. Como jogador, quero que a Efêmera custe metade e dure 3 Batalhas, para comprar força para agora.
10. Como jogador, quero ver no painel e na Ficha os dias que faltam na Efêmera, para não ser pego de surpresa.
11. Como jogador, quero que a Arrendada custe um terço e cobre 5 de ouro por Espólio, para jogar já o que ainda não posso pagar.
12. Como jogador, quero que a cobrança da Arrendada pare em zero, para nunca ficar devendo.
13. Como jogador, quero que a Fincada entre um nível acima e não saia do Lote, para pesar força contra liberdade.
14. Como jogador, quero ver "Mover" e "Demolir" apagados na Fincada, com o motivo, para entender a trava.
15. Como jogador, quero que o Selo passe para uma construção sem Selo ao subir o nível dela, para o Selo não se perder.
16. Como jogador, quero pagar o preço normal quando o Selo não passa, para não pagar por nada.
17. Como jogador, quero que a Lendária mantenha o Selo do Ingrediente e perca só a Efêmera, para a Fusão não sumir em 3 dias.
18. Como jogador, quero ver na Ficha o Selo e o que ele fez nas contas, para entender o número.

### Demolição

19. Como jogador, quero demolir qualquer Lote ocupado no Planejamento, para corrigir uma decisão antiga.
20. Como jogador, quero ver o ouro que volta antes de confirmar, para comparar com o que perco.
21. Como jogador, quero confirmar com um segundo clique, para não demolir sem querer.
22. Como jogador, quero que uma escolha pendente bloqueie a demolição daquela construção, para não perder a escolha.
23. Como jogador, quero o Decreto Espólio das ruínas, para demolir virar uma build.
24. Como jogador, quero o Decreto Alicerces, para reconstruir no mesmo Lote valer a pena.
25. Como jogador, quero ver a marca dos Alicerces no Lote, para saber onde reconstruir.
26. Como jogador, quero a Dádiva Pira, que devolve todo o ouro, para uma virada de build sem prejuízo.
27. Como jogador, quero que demolir algo jogado no mesmo dia não alimente essas cartas, para a regra não virar um truque de ouro infinito.
28. Como jogador, quero que a Lendária na Mão fique apagada se eu demolir o Ingrediente, para entender por que não posso jogá-la.

### Teto de tropas

29. Como jogador, quero que toda tropa comprada valha alguma coisa, mesmo acima do teto.
30. Como jogador, quero que a ordem dos Lotes não mude quem perde tropa, para o Tabuleiro ser justo.
31. Como jogador, quero ver quantas tropas eu teria e a Força extra que recebi, para entender o exército que entrou.
32. Como jogador, quero ver a mesma conta por Esquadrão na Ficha.

### Cantos do Lote

33. Como jogador, quero cada informação sempre no mesmo canto do Lote, para ler o Tabuleiro de relance.
34. Como jogador, quero que os Selos sumam durante a Batalha, para a luta ficar limpa.
35. Como desenvolvedor, quero os cantos do Terreno, da Planta e das marcas já reservados, para as próximas etapas não redesenharem o Lote.

### Bot

36. Como desenvolvedor, quero que o bot jogue cartas com Selo pelo preço ajustado, para as runs passarem pelo conteúdo novo.
37. Como desenvolvedor, quero no relatório a taxa de escolha e de vitória por Selo.

## Implementation Decisions

### Carta com Selo

- Mão e Reserva hoje guardam só o identificador da carta. Passam a guardar uma carta com identificador e Selo opcional. É a mudança mais larga da etapa e vem primeiro, sem mudar comportamento.
- O preço de uma carta passa a depender também do Selo, numa única função pura usada por jogada, validação, tela e bot.
- O Selo é um tipo novo com cinco valores. Funções puras dizem quais cabem em cada carta, o preço e o que acontece ao subir nível.
- A construção e a Melhoria no Lote guardam Selo, dias restantes da Efêmera e se já passaram por uma Batalha. Os Poderes guardam o Selo no espaço deles.
- Os Decretos hoje são só uma contagem por tipo. Passam a guardar também as cópias com Selo, para a Dourada render, a Arrendada cobrar e a Efêmera tirar uma cópia.
- A Gêmea dobra o Esquadrão no mesmo ponto em que a Cidadela já dobra, e a Melhoria Gêmea conta duas vezes no cálculo de Área de influência.
- O Espelho copia o efeito em dobro da Gêmea, mas não o ouro, a cobrança nem o prazo. A Cópia régia dá uma cópia sem Selo.
- **Ordem no Espólio**: ouro e Juros, Dourada, cobrança da Arrendada, e por fim a saída das Efêmeras.

### Demolição

- Cada Lote passa a registrar o ouro pago de fato nele: carta com Selo, níveis e Lendária. O registro acompanha o conteúdo quando ele muda de Lote. O valor inicial é zero, inclusive na construção inicial.
- Demolir é uma ordem nova do Planejamento, com validação pura que devolve o motivo da recusa.
- Todas as formas de demolir passam pelo mesmo ponto: painel, Pira e fim da Efêmera. Ele libera o Lote, devolve o ouro devido e avisa as cartas que reagem.
- O acumulado da Arena some com ela.
- O número de Demolições que contam fica no estado da run, e o do Espólio das ruínas junto do Decreto, como na Crônica de guerra.
- A marca dos Alicerces fica no Lote, não no conteúdo, e existe mesmo sem o Decreto, para valer se ele vier depois. Só aparece na tela com o Decreto ativo.
- As três cartas entram no catálogo com as regras de carta inútil: a Pira pede um Lote que possa ser demolido.

### Teto de tropas

- O corte por Esquadrão sai da soma em ordem de Lote e vira uma função pura: recebe os tamanhos pedidos e o teto, e devolve tamanho e Força extra de cada um.
- A Força extra das tropas multiplica vida, dano e cura depois de todas as outras camadas.
- Quem volta à vida reocupa o lugar que deixou, com a mesma Força extra.
- O teto é um número do balanceamento.

### Bot e documentação

- O bot joga cartas com Selo como qualquer outra, ordenando pelo preço ajustado, e nunca demole.
- Cada ticket move a sua parte da seção 12 do GDD para a seção definitiva e tira os termos de "Planejado" do `GLOSSARY.md`.
- Demos novas: `seals` (Mão com Selos), `demolish` (painel com o ouro que volta), `troop-cap` (aviso acima do teto) e `board-marks` (os cantos no caso mais cheio).

## Testing Decisions

- **Um bom teste** verifica o que se vê no jogo ou o resultado de uma regra pura, sem depender de nomes de sistemas.
- **Camada principal, cenários no `Sim`**, a mesma das versões anteriores:
  - jogar uma carta com cada Selo cobra o preço certo e dá o efeito;
  - a Dourada rende no Espólio, e a Arrendada cobra sem deixar ouro negativo;
  - a Efêmera sai no Espólio da terceira Batalha;
  - a Fincada entra no nível 2, abre o Aprimoramento e recusa mover e demolir;
  - subir o nível passa o Selo só para quem não tem, e a Efêmera nunca passa;
  - a Fusão mantém o Selo e remove a Efêmera;
  - demolir devolve metade do ouro pago e libera o Lote; a construção inicial devolve só metade dos níveis;
  - o Espólio das ruínas cresce com uma construção que já lutou e não cresce com uma do mesmo dia;
  - Alicerces e Fincada juntas param no nível 3;
  - a Pira devolve tudo, e a Gêmea demole dois Lotes;
  - com 500 tropas pedidas entram 250, com o dobro de vida, dano e cura, e cada Esquadrão tem ao menos 1;
  - uma tropa que volta pelo Cemitério cabe e mantém a Força extra.
- **Camada secundária, funções puras**: Selos possíveis por carta, preço por Selo, corte do teto, ouro devolvido, recusas da Demolição.
- **Prior art**: os testes de Reserva, preço de carta, mover, níveis, Esquadrões e Cópia régia.
- **Testes atuais** que fixam 80 tropas ou a perda do excedente mudam junto da regra.
- **Desempenho**: a `horde` com 250 tropas contra 250 inimigos precisa ser medida em release numa máquina com placa de vídeo, por uma pessoa.

## Out of Scope

- Terreno, Planta e marca da Vidente: só os cantos ficam reservados.
- Convertidos e as 50 vagas deles (etapa 3).
- Casa dos selos (etapa 7).
- Selo na carta Lendária.

## Further Notes

- **Ordem sugerida**: carta com Selo sem efeito, os cinco Selos, Demolição, cartas de Demolição, teto, cantos do Lote, medição.
- **Medição**: a etapa fecha com 1.000 runs por política, dentro da tabela "Dificuldade" do GDD. Os sorteios novos mudam a sequência aleatória, então a comparação com a v9 é por taxa, não seed a seed.
- **Duração**: uma pessoa joga uma run cronometrada até a Vitória.
- **Decisões tomadas nesta spec, fora do grilling**: a ordem dos Selos no Espólio; a marca dos Alicerces existe sem o Decreto e só aparece com ele.
