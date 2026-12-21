# Spec v7: Loop de gameplay (Reserva, Traços, Arquétipos e bot de balanceamento)

**Status:** ready-for-agent

## Problem Statement

A rodada tem quase uma decisão só, "qual das 3 cartas eu compro", e pouca coisa no jogo força essa decisão a ser difícil.

- **A Onda não faz perguntas.** Os inimigos são as mesmas 4 unidades do jogador, e as Facções só mudam a proporção e dois Papéis. Com a Batalha da v6, a resposta para quase toda Onda é "mais atributo". A escolha de Facção no Espólio vale pouco: duas opções, com +10 de ouro, +20 de ouro ou uma Rara.
- **A Mão não tem memória.** Saem 3 cartas e o resto é descartado. Chegar ao nível 3 ou fechar uma Fusão depende de a carta certa voltar, e a única ferramenta é trocar a Mão.
- **Só existe um motor.** Pacto de sangue, Morte explosiva, Cemitério e Mártires se alimentam entre si. As outras cartas somam +20–25% de atributo, e soma de atributo não dá a sensação de quebrar o jogo, que é o pilar do GDD.
- **Os Juros viram ruído.** O teto é 5 de ouro por rodada: uns 10% da renda na rodada 1 e uns 3% na rodada 12. Usura, Tesouraria, a Casa da Moeda, duas Relíquias e o Tesouro do Rei dependem deles.
- **Vencer uma elite não tem pico.** As rodadas 5 e 10 só melhoram a raridade da Mão seguinte.
- **Não há medida.** A curva de dificuldade, o ouro parado no fim da run e as cartas que ninguém escolhe são hipóteses, sem número nenhum.

## Solution

1. **Bot de balanceamento**: um comando à parte joga runs inteiras no `Sim` com três políticas simples e imprime um relatório. Ele dá a linha de base antes das mudanças e fecha a v7 com o ajuste dos números.
2. **Reserva**: um espaço fora da Mão que guarda 1 carta para as rodadas seguintes.
3. **Juros com teto crescente**: o teto passa a ser 5 + número da rodada.
4. **Traços**: seis regras extras que valem para a Onda inteira, independentes da Facção e do Papel.
5. **Espólio com 3 opções**: as três Facções escolhíveis, uma sempre sem Traço, com prêmio pelo número de Traços.
6. **Escolha pós-elite**: vencer as rodadas 5 e 10 abre a escolha de 1 entre 3 Decretos, grátis.
7. **Arquétipos**: Morte, Abate, Cura e Ouro. Uma marca oculta nas cartas pesa o sorteio, e 9 cartas novas montam os motores de Abate, Cura (com o Escudo) e Ouro.

## User Stories

### Bot

1. Como desenvolvedor, quero rodar um comando que joga centenas de runs sem janela, para medir o jogo sem jogar à mão.
2. Como desenvolvedor, quero três políticas (aleatória, gulosa e poupadora), para ver o piso, o jogador médio e a build de economia.
3. Como desenvolvedor, quero que a mesma seed com a mesma política dê sempre a mesma run, para comparar antes e depois de uma mudança.
4. Como desenvolvedor, quero um relatório com vitória por política, rodada da derrota, vida do castelo por rodada, ouro parado por rodada e taxa de escolha de cada carta, para achar a curva, a bola de neve e as cartas mortas.
5. Como desenvolvedor, quero salvar o relatório num arquivo, para guardar a linha de base.
6. Como desenvolvedor, quero que o bot fique fora do `cargo test`, para a suíte não ficar lenta.

### Reserva

7. Como jogador, quero guardar uma carta da Mão na Reserva, para jogá-la numa rodada em que eu tenha ouro ou em que ela combine.
8. Como jogador, quero que guardar seja grátis e que o preço só seja pago ao jogar a carta, para guardar ser uma decisão de plano, não de ouro.
9. Como jogador, quero que guardar com a Reserva cheia troque as duas cartas de lugar, para nunca perder uma carta por engano.
10. Como jogador, quero que trocar a Mão não mexa na Reserva, para a carta guardada estar segura.
11. Como jogador, quero jogar a carta da Reserva em qualquer Planejamento, como se estivesse na Mão.
12. Como jogador, quero poder guardar a Lendária, para não perdê-la numa rodada sem ouro.
13. Como jogador, quero que a carta da Reserva que ficou sem uso possível apareça apagada, para entender por que não posso jogá-la.
14. Como jogador, quero que a Reserva comece vazia em toda run.

### Juros

15. Como jogador, quero que o teto de Juros cresça a cada rodada, para guardar ouro continuar valendo a pena no fim da run.
16. Como jogador, quero ver o teto atual no topo da tela, junto dos Juros previstos, para saber quanto vale guardar.

### Traços

17. Como jogador, quero que uma Onda possa ter um Traço, para cada Batalha pedir uma resposta diferente.
18. Como jogador, quero ver o Traço na prévia da Onda, com nome, ícone e regra, para decidir o Planejamento sabendo o que vem.
19. Como jogador, quero que os inimigos de uma Onda com Traço tenham um tingimento próprio, para reconhecer o Traço na Batalha.
20. Como jogador, quero a Onda Blindada, que recebe metade do dano de flechas e Torres, para ter que levar corpo a corpo.
21. Como jogador, quero a Onda Vingativa, em que os inimigos explodem ao morrer, para pensar onde minha Linha de frente luta.
22. Como jogador, quero a Onda Regenerante, em que os inimigos recuperam vida, para precisar de dano concentrado.
23. Como jogador, quero a Onda Veloz, em que os inimigos andam e batem mais rápido, para proteger a Retaguarda.
24. Como jogador, quero a Onda Profana, em que a cura das minhas tropas vale metade, para não depender só de cura.
25. Como jogador, quero a Onda Miserável, em que os abates não pagam ouro, para pesar o prêmio contra a renda perdida.
26. Como jogador, quero que as rodadas 1 e 2 não tenham Traço, para aprender o jogo antes.
27. Como jogador, quero que as elites das rodadas 5 e 10 venham com 1 Traço mostrado antes, para me preparar.
28. Como jogador, quero que o chefe não tenha Traço, para a última Batalha ser sobre ele.

### Espólio

29. Como jogador, quero escolher entre as três Facções no Espólio, para ler a tela sempre do mesmo jeito.
30. Como jogador, quero que uma das três opções seja sempre sem Traço, para o Traço ser escolha e nunca imposição.
31. Como jogador, quero que da rodada 9 em diante uma opção possa ter 2 Traços, para o risco crescer com a run.
32. Como jogador, quero ver o prêmio de cada opção antes de escolher, para pesar risco e ganho.
33. Como jogador, quero que a opção sem Traço pague pouco ouro, para a segurança ter preço.
34. Como jogador, quero que a opção com 1 Traço dê ouro maior, uma Rara garantida ou o reparo do castelo.
35. Como jogador, quero que a opção com 2 Traços dê um Decreto grátis ou um "Expandir território" grátis.
36. Como jogador, quero que nunca me ofereçam um prêmio que eu não possa receber (expandir com o Tabuleiro 5×5, reparar o castelo inteiro).

### Escolha pós-elite

37. Como jogador, quero escolher 1 entre 3 Decretos, de graça, depois de vencer as rodadas 5 e 10, para a vitória sobre a elite ser um pico.
38. Como jogador, quero que os 3 Decretos sejam diferentes entre si e possam repetir um que eu já tenho, para dobrar a aposta na minha build.
39. Como jogador, quero que a escolha seja obrigatória antes do Planejamento seguinte, para não perdê-la.
40. Como jogador, quero que as opções desvirem como a Mão, para o momento ter o mesmo suspense.

### Arquétipos

41. Como jogador, quero que cartas do Arquétipo que eu já comecei apareçam mais, para conseguir fechar um motor sem depender só de sorte.
42. Como jogador, quero o Decreto Sede de sangue, em que cada abate acelera o Esquadrão que matou até o fim da Batalha.
43. Como jogador, quero a Melhoria Troféus, em que os abates das construções na Linha contam em dobro, para bônus e para ouro.
44. Como jogador, quero o Decreto Golpe de misericórdia, em que o dano que sobra de um abate passa para o inimigo mais próximo, para encadear abates.
45. Como jogador, quero que o abate de uma explosão da Morte explosiva conte para o Esquadrão da tropa que explodiu, para Morte e Abate se combinarem.
46. Como jogador, quero o Decreto Égide, em que a cura que sobra vira Escudo, para a cura nunca ser desperdiçada.
47. Como jogador, quero ver o Escudo como um trecho claro na barra de vida.
48. Como jogador, quero a Melhoria Santuário, em que tropas da Coluna com Escudo causam mais dano.
49. Como jogador, quero o Decreto Retribuição, em que um Escudo que quebra causa dano em área igual ao que absorveu.
50. Como jogador, quero que toda cura gere Escudo (monge, Altar, Catedral, Mártires e Cura divina), para as cartas antigas entrarem no motor.
51. Como jogador, quero o Decreto Mercenários, em que o ouro guardado dá dano às tropas, para guardar competir com construir.
52. Como jogador, quero a Melhoria Cofre-forte, em que o ouro guardado conta em dobro para as construções na Cruz.
53. Como jogador, quero o Decreto Soldo, em que o ouro guardado dá tropas a mais por Esquadrão.
54. Como jogador, quero ver na Ficha da construção os bônus que ela recebe de Sede de sangue, Santuário, Mercenários, Cofre-forte e Soldo, com a origem.

### Balanceamento

55. Como desenvolvedor, quero fechar a v7 ajustando os números com o bot até metas mensuráveis, para o balanceamento não depender de opinião.

## Implementation Decisions

- **Bot**
  - Roda sobre o `Sim` (Perfil em memória, sem disco), com seeds fixas, como um comando separado do jogo e dos testes. O comando fica documentado no `CLAUDE.md`.
  - O `Sim` hoje só existe em compilação de teste; ele passa a ficar acessível ao comando do bot. O comando vive em `examples/`, para o `cargo run` continuar abrindo o jogo.
  - Uma política é uma função pura: recebe o estado visível do Planejamento (Mão, Reserva, ouro, Tabuleiro, Decretos, prévia da Onda) e devolve a próxima jogada ou "Batalhar".
  - **Aleatória**: qualquer jogada válida, ao acaso.
  - **Gulosa**: prefere construção de tropa (Quartel, Arquearia, Lançaria, Monastério) a qualquer outra carta; dentro de cada grupo, compra a mais cara que cabe no ouro. Posiciona no Lote que afeta (ou é afetado por) mais construções.
  - **Poupadora**: igual à gulosa, mas só gasta o que passar do ouro necessário para o teto de Juros da rodada.
  - Nas três: cada Poder é usado no Grito, no centro da massa inimiga; a Facção, o Aprimoramento, a Especialização e o Decreto pós-elite são escolhidos ao acaso.
  - Relatório em texto: vitória por política, histograma da rodada de derrota, vida média do castelo por rodada, ouro guardado ao apertar "Batalhar" por rodada e taxa de escolha por carta (vezes jogada ÷ vezes oferecida).
- **Reserva**
  - Estado da run com no máximo 1 carta, fora da Mão. Começa vazia e é zerada no início da run. O descarte da Mão ao começar a Batalha não a toca, nem a troca de Mão.
  - Guardar é uma mensagem com o espaço da Mão. Com a Reserva cheia, as duas cartas trocam de lugar.
  - Na tela, a Mão continua por clique, como hoje: clicar numa carta a seleciona, e clicar no espaço da Reserva a guarda. Clicar na carta da Reserva a seleciona para jogar.
  - A carta da Reserva é jogada com as mesmas validações e o mesmo preço de uma carta da Mão.
  - Qualquer carta pode ser guardada, inclusive a Lendária. Uma Lendária na Reserva conta como oferecida e não é oferecida de novo: a oferta, que hoje só exclui Fusões já no Tabuleiro, passa a excluir também a Fusão cuja carta está na Reserva.
  - Uma carta da Reserva sem jogada válida continua lá, apagada.
  - As políticas gulosa e poupadora do bot guardam a carta mais cara que não coube no ouro.
- **Juros**
  - Continuam +1 a cada 10 de ouro guardado. O teto base passa a ser 5 + número da rodada. Usura, o Aprimoramento do Mercado, as Relíquias e a Casa da Moeda continuam somando ao teto, e o Tesouro do Rei continua tirando o teto.
  - O teto é calculado por uma única função, usada pela regra e pelo topo da tela (hoje a conta está repetida nos dois lugares). Com o Tesouro do Rei, o topo mostra "sem teto".
- **Traços**
  - Um Traço é um valor da Onda, guardado no plano da Onda junto da Facção. Uma Onda tem 0, 1 ou 2 Traços diferentes.
  - Números iniciais no `Balance`:
    - **Blindada**: metade do dano de arqueiros e de Torres, inclusive o dano em área das flechas e das Torres (Flechas de fogo, Flechas perfurantes, Torre incendiária). Poderes não são reduzidos. Usa a redução de dano por tipo de atacante da v6, que hoje reconhece só o arqueiro e precisa passar a reconhecer a Torre e o dano em área.
    - **Vingativa**: o inimigo explode ao morrer e fere as tropas num raio pequeno. Respeita o teto de reações em cadeia por quadro.
    - **Regenerante**: o inimigo recupera uma fração da vida máxima por segundo.
    - **Veloz**: +25% de velocidade e de cadência.
    - **Profana**: a cura recebida pelas tropas vale metade, e o Escudo gerado também.
    - **Miserável**: abates não pagam ouro, inclusive o ouro extra de Tesouraria, Flechas de caça, Espólio de guerra, Aprimoramento do Mercado e Troféus. O prêmio da opção não é afetado. O ouro por abate hoje sai de vários sistemas; todos passam a consultar a mesma regra.
  - Rodadas 1 e 2 sem Traço. As elites (5 e 10) têm 1 Traço sorteado, mostrado no Espólio da rodada anterior. O chefe não tem Traço.
  - Cada Traço tem ícone, nome, texto de uma linha e uma cor de tingimento, usados na prévia da Onda, nas opções do Espólio e nos inimigos. O tingimento precisa sobreviver à troca de animação e ao clarão de golpe, que hoje sobrescrevem a cor do sprite.
- **Espólio com 3 opções**
  - As opções são sempre Vermelha, Amarela e Roxa, nessa ordem. A escolha já existe para a rodada 2, como hoje: ali as três opções vêm sem Traço e com o prêmio de ouro pequeno.
  - Da rodada 3 à 8, as opções têm 0, 1 e 1 Traços. Da rodada 9 em diante, têm 0, 1 e 2. Qual Facção recebe cada quantidade é sorteado, e os Traços de opções diferentes são diferentes.
  - O prêmio vem do número de Traços, não da Facção:
    - **0**: ouro pequeno (o prêmio atual da Vermelha).
    - **1**: um entre ouro maior, Rara garantida na próxima Mão e reparo do castelo.
    - **2**: um entre Decreto aleatório grátis e "Expandir território" grátis.
  - Um prêmio que não pode ser entregue não entra no sorteio da opção (expandir com o Tabuleiro 5×5, reparo com o castelo inteiro).
  - Entrega: o ouro é pago no Espólio da Onda escolhida, como hoje. A Rara, o reparo, o Decreto e a expansão chegam no começo do Planejamento seguinte, antes da Onda escolhida.
  - A entrega da Rara não zera as trocas grátis da Mão, como acontece hoje ao reconstruir a Mão.
  - O Decreto do prêmio é sorteado com o peso de Arquétipo.
- **Escolha pós-elite**
  - Ao vencer as rodadas 5 e 10, fica pendente uma escolha de 1 entre 3 Decretos diferentes, grátis, que bloqueia o Planejamento até ser feita. Usa a tela de escolha genérica da v5, com a revelação.
  - A escolha pendente e a resposta ficam na lógica, visíveis ao `Sim` e ao bot; hoje o estado da tela de escolha é só de view. A tela passa a atender três origens (Aprimoramento, Especialização e Decreto) sem que uma apague a pendência da outra nem leia a resposta da outra, e o bloqueio da Batalha passa a considerar a escolha de Decreto.
  - O sorteio usa o peso de Arquétipo e pode trazer um Decreto que o jogador já tem.
  - A raridade melhorada da Mão depois da elite sai do jogo, junto do seu número no `Balance`.
- **Arquétipo**
  - Marca opcional em cada carta do catálogo. Uma carta tem no máximo uma.
  - Marcas iniciais:
    - **Morte**: Pacto de sangue, Morte explosiva, Mártires, Cemitério.
    - **Abate**: Espólio de guerra, Tesouraria, Sede de sangue, Troféus, Golpe de misericórdia.
    - **Cura**: Monastério, Altar, Cura divina, Égide, Santuário, Retribuição.
    - **Ouro**: Mercado, Usura, Mercenários, Cofre-forte, Soldo.
  - O jogador "tem" um Arquétipo quando tem uma carta dele: construção ou Melhoria no Tabuleiro, Decreto ativo ou Poder num espaço. O sorteio da Mão hoje não recebe os Decretos ativos e passa a receber.
  - Cartas de um Arquétipo que o jogador tem pesam o dobro na Mão, na escolha pós-elite e no Decreto de prêmio. Esse peso se multiplica com o peso atual de construção que pode subir de nível.
  - A marca não aparece para o jogador.
- **Abate**
  - **De quem é o abate**: do Esquadrão da tropa que deu o golpe; da Torre que atirou; de ninguém, se veio de um Poder; do Esquadrão da tropa que explodiu, na Morte explosiva.
  - Hoje Poderes e Morte explosiva não registram autoria, e o abate fica com quem bateu por último; os dois passam a registrar. A explosão precisa levar a construção de origem da tropa, que já não existe quando a explosão dispara. O relatório da Batalha usa a mesma autoria.
  - **Sede de sangue** (Decreto, Incomum): cada abate dá +4% de cadência ao Esquadrão que matou, até o fim da Batalha, com teto no `Balance`. Vale também para Torres.
  - **Troféus** (Melhoria em Linha, Incomum): abates das construções na área contam em dobro para os efeitos de abate e para o ouro.
  - **Golpe de misericórdia** (Decreto, Raro): o dano que sobra de um abate passa para o inimigo mais próximo do morto. Pode encadear, dentro do teto de reações por quadro.
- **Cura e Escudo**
  - **Escudo**: vida extra temporária de uma tropa. Absorve dano antes da vida, depois das reduções de dano, e some no fim da Batalha. A Fortaleza de ferro devolve dano também do que o Escudo absorveu. A tropa que volta pelo Cemitério ou pela Legião volta sem Escudo.
  - **O que conta como cura**: a cura do monge (inclusive a Cura em área), a regeneração do Altar, o pulso da Catedral, a cura dos Mártires, a cura do Relicário e o Poder Cura divina.
  - Hoje monge, Altar, Catedral e Cura divina pulam as tropas de vida cheia. Com a Égide ativa, essas curas passam a alcançar também tropas de vida cheia, com os feridos sempre na frente. Sem a Égide, nada muda.
  - O bloqueio dos Escudeiros hoje devolve o dano bloqueado como cura. Ele deixa de contar como cura: não gera Escudo e não é cortado pela Profana.
  - **Égide** (Decreto, Incomum): a cura que sobra numa tropa de vida cheia vira Escudo, até metade da vida máxima.
  - **Santuário** (Melhoria em Coluna, Incomum): tropas das construções na área causam mais dano enquanto têm Escudo.
  - **Retribuição** (Decreto, Raro): quando um Escudo quebra, causa dano em área igual ao que ele absorveu.
  - A barra de vida aparece enquanto a tropa tem Escudo, com o Escudo num trecho claro na ponta.
- **Ouro**
  - O ouro guardado é medido uma vez, no começo da Batalha, e nada é gasto.
  - **Mercenários** (Decreto, Incomum): +1% de dano das tropas a cada 10 de ouro guardado, com teto no `Balance`.
  - **Cofre-forte** (Melhoria em Cruz, Incomum): para as construções na área, o ouro guardado conta em dobro em Mercenários e Soldo.
  - **Soldo** (Decreto, Raro): +1 tropa por Esquadrão a cada 50 de ouro guardado, com teto no `Balance` e dentro do teto de tropas vivas.
  - Os bônus de dano novos (Mercenários, Santuário) entram pelo mesmo caminho dos Decretos de dano, porque a escala de dano das tropas é reescrita a cada passo.
- **Preços**: as cartas novas usam as faixas atuais (Melhoria comum, Melhoria rara, Decreto).
- **Ficha**: os bônus de Sede de sangue (o acumulado na Batalha), Santuário, Mercenários, Cofre-forte e Soldo entram na lista de efeitos da construção, com a origem. A Ficha hoje recebe só Tabuleiro, Decretos e `Balance`; passa a receber também o ouro guardado e o acumulado da Batalha. O total de tropas da Ficha, que hoje não soma Casa nem Relíquia, passa a bater com o Esquadrão que sai de fato.
- **Demos de captura**: `reserve` (Mão com uma carta na Reserva), `traits` (Espólio com as 3 opções, Traços e prêmios), `shield` (tropas com Escudo na Batalha) e `elite-choice` (escolha de Decreto pós-elite).
- **GDD**: cada ticket atualiza a parte do GDD que muda (Planejamento, Espólio, Cartas, catálogo e Ondas).
- **Sistemas finos**: políticas do bot, sorteio das opções e dos prêmios, peso de Arquétipo, teto de Juros, autoria do abate, conversão de cura em Escudo, absorção de dano e bônus por ouro guardado ficam em funções livres testadas no próprio arquivo.

## Testing Decisions

- **Um bom teste** verifica comportamento visível no jogo ou o resultado de uma regra pura, sem depender de nomes de sistemas nem da ordem deles.
- **Camada principal, cenários no `Sim`**:
  - guardar uma carta, começar a Batalha e encontrá-la na Reserva no Planejamento seguinte; trocar a Mão não a muda; guardar com a Reserva cheia troca as duas; jogar da Reserva cobra o preço;
  - a Lendária guardada não é oferecida de novo e pode ser jogada depois;
  - o teto de Juros na rodada 10 é maior que na rodada 1;
  - cada Traço tem efeito visível: sob o mesmo ataque, o inimigo Blindado perde metade da vida para flechas e o mesmo para golpes corpo a corpo; o Vingativo fere a tropa ao lado ao morrer; o Regenerante recupera vida; o Veloz chega antes; na Profana, a mesma cura recupera metade; na Miserável, um abate não paga ouro;
  - as rodadas 1 e 2 não têm Traço, as elites têm 1 e o chefe não tem;
  - as opções para a rodada 2 são as três Facções, todas sem Traço; as opções para a rodada 3 são as três Facções, com exatamente uma sem Traço; escolher uma opção planeja a Onda com aquela Facção e aqueles Traços e entrega o prêmio mostrado;
  - vencer a rodada 5 deixa uma escolha de Decreto pendente, a Batalha fica bloqueada, e escolher ativa o Decreto sem cobrar ouro;
  - com Sede de sangue, um Esquadrão ataca mais rápido depois de abater; com Golpe de misericórdia, um golpe grande mata dois inimigos fracos; a explosão da Morte explosiva dá o abate ao Esquadrão de quem explodiu;
  - com Égide, o monge cura uma tropa de vida cheia quando não há feridos, isso cria Escudo, e o golpe seguinte não tira vida; sem Égide, o monge continua ignorando quem está de vida cheia; o bloqueio dos Escudeiros não gera Escudo; com Retribuição, o Escudo que quebra fere o inimigo ao lado; a tropa que volta pelo Cemitério volta sem Escudo;
  - com Mercenários, as tropas causam mais dano com ouro guardado do que sem; com Soldo, o Esquadrão sai maior; com Cofre-forte, só as construções na área recebem o dobro.
- **Camada secundária, funções puras**:
  - políticas do bot em estados montados à mão (a gulosa prefere construção de tropa e, dentro do grupo, compra a mais cara que cabe; a poupadora preserva o ouro do teto);
  - sorteio das opções: três Facções, quantidades de Traço por rodada, Traços diferentes entre opções, mesma seed dá o mesmo resultado;
  - sorteio do prêmio por número de Traços, sem prêmios que não podem ser entregues;
  - peso de Arquétipo no sorteio (participação medida por amostragem, como nos testes atuais de raridade);
  - teto de Juros por rodada;
  - autoria do abate;
  - conversão de cura em Escudo com o teto, e absorção de dano com reduções;
  - bônus de dano e de tropas por ouro guardado, com teto e com Cofre-forte.
- **Prior art**: os testes de escolha de Facção e de prêmio (`rounds/enemy_choice.rs`), os testes de sorteio da Mão por amostragem, os testes de Decretos e de Especializações no `Sim` e os testes de redução de dano da v6.
- **Testes atuais**: os que fixam "duas opções de Facção", "prêmio pela Facção" e "raridade melhorada depois da elite" são atualizados ou removidos junto da regra.
- **Bot**: as políticas têm testes puros, e um teste curto roda uma run inteira com uma seed e confere que ela termina. As centenas de runs do relatório ficam fora do `cargo test`.

## Out of Scope

- Relíquias, Casas e Brasões: nenhuma mexe em Reserva, Traços ou Arquétipos nesta versão.
- Lendárias e Fusões novas. Chuva eterna, Catedral e Tesouro do Rei já servem de topo para Abate, Cura e Ouro.
- Unidades, Papéis, Facções e sprites novos. Traços e Escudo usam tingimento e o que o pacote já tem.
- Eventos entre rodadas.
- Mais de 1 espaço na Reserva.
- Mostrar o Arquétipo ao jogador.
- A Formação obedecer à velocidade: fica no ticket 05 da v6.
- Som e música.

## Further Notes

- As decisões vieram de um grilling com o usuário, em 4 rodadas e 31 perguntas, todas aceitas como recomendadas. Os termos novos (Reserva, Traço, Escudo, Arquétipo) estão no `GLOSSARY.md`.
- A v7 começa depois de a v6 terminar. Os Traços dependem da Batalha nova (Onda inteira, IA simples, Formação e Grito). O bot, a Reserva e os Juros não dependem, mas o bot usa o Grito para soltar os Poderes.
- Três regras foram fechadas ao escrever a spec, sem pergunta própria no grilling, e valem revisão: a distribuição fixa de Traços por opção (0/1/1 e depois 0/1/2), o momento de entrega de cada prêmio e a lista inicial de cartas de cada Arquétipo.
- Uma exploração do código depois do grilling corrigiu quatro pontos, confirmados pelo usuário: a rodada 2 já tem escolha de Facção e continua tendo; a Reserva é por clique, porque a Mão não tem arraste; com a Égide as curas alcançam tropas de vida cheia; a Cura em área e o Relicário contam como cura. Os outros achados viraram itens nos tickets.
- Um prêmio é sorteado no Espólio e entregue no começo do Planejamento seguinte, antes da Onda escolhida (o ouro é pago no Espólio dessa Onda, como diz a seção "Espólio com 3 opções"). Se na entrega ele não puder mais ser dado (castelo inteiro, Tabuleiro 5×5), vira o ouro maior.
- Metas do balanceamento final, no Brasão 0: a gulosa vence entre 40% e 60% das runs; a aleatória, menos de 5%; nenhuma rodada concentra mais de um terço das derrotas, que ficam entre as rodadas 6 e 15; nenhuma carta tem taxa de escolha da gulosa abaixo de um quinto da média.
- Ordem de entrega: bot → Reserva → Juros → Traços → Espólio → pós-elite → Arquétipo no sorteio → Abate → Cura → Ouro → balanceamento.
