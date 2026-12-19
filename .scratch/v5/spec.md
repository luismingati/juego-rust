# Spec v5: Escolhas empolgantes (revelação, Ficha, Aprimoramento, Especializações e Lendárias)

**Status:** ready-for-agent

## Problem Statement

O jogo está bom, mas falta empolgação no momento de escolher. A Mão aparece pronta, sem nenhum suspense, e uma carta Rara chega igual a uma Comum. Também não existe nada que faça o jogador pensar "veio o lendário, vou ter que pegar esse".

As combinações existem, mas o jogo não as recompensa nem as revela. Juntar Cemitério com Morte explosiva, ou Arquearia com Farol, só soma números, e nada sinaliza que o jogador achou algo especial.

A progressão das construções também é rasa:
- o nível 2 só aumenta números, sem nenhuma decisão;
- o nível 3 oferece só duas Especializações;
- Mercado e Alojamento não têm escolha nenhuma.

Por fim, o jogador não consegue ver o que está acontecendo no Tabuleiro:
- ao olhar uma Melhoria já posicionada, não vê quais construções ela afeta nem qual é o efeito;
- ao olhar uma construção, não vê quais efeitos ela recebe nem como vários efeitos se somam.

## Solution

Cinco adições que só aproveitam o que já existe, sem tipos de carta, unidades ou assuntos novos:

1. **Revelação**: a Mão entra com as cartas viradas, que desviram uma a uma. A Rara chega com brilho dourado. A Lendária desvira por último, com suspense: a carta treme, solta um feixe roxo e a câmera dá um pequeno tremor. As telas de Aprimoramento e de Especialização usam a mesma linguagem.
2. **Ficha**: passar o mouse num Lote ocupado, no Planejamento ou na Batalha, abre um painel.
   - Numa Melhoria, destaca a Área de influência e as construções afetadas, e mostra nome, formato e efeito.
   - Numa construção, mostra Nível, Aprimoramento, Especialização e Lendária, e os efeitos recebidos somados por atributo com a origem de cada um. Também destaca os Lotes de origem.
3. **Aprimoramento**: ao chegar ao nível 2, toda construção oferece 1 entre 2 bônus pequenos de atributo, sorteados de um conjunto de 3 da própria construção.
4. **3ª Especialização**: o nível 3 passa a oferecer 1 entre 3 Especializações. A nova opção de cada construção é uma ponte com outra mecânica (Peso, Corredores, ouro de abate, Mártires, Sitiantes).
5. **Lendárias por Fusão**:
   - Ao reunir os Ingredientes de uma Fusão, a próxima Mão traz a Lendária garantida como 4ª carta.
   - Jogada sobre o Ingrediente do Tabuleiro, ela o transforma, somando um efeito forte sem perder nada.
   - As receitas são secretas até a primeira descoberta, e o Perfil lembra as descobertas.
   - A Lendária nunca sai no sorteio normal de raridade (ADR 0001).

## User Stories

### Revelação

1. Como jogador, quero que as cartas da Mão entrem viradas e desvirem uma a uma, para sentir suspense a cada Planejamento.
2. Como jogador, quero que a revelação aconteça também quando eu troco a Mão, para que pagar pela troca tenha o mesmo gosto de abrir cartas novas.
3. Como jogador, quero que uma carta Rara chegue com um brilho dourado que pulsa e assenta, para notar na hora que tirei algo bom.
4. Como jogador, quero que a carta Lendária desvire por último, tremendo, com feixe roxo e tremor de câmera, para viver o momento "veio o lendário".
5. Como jogador, quero que uma carta só possa ser clicada depois de desvirada, para não jogar sem querer algo que nem vi.
6. Como jogador, quero que a revelação inteira seja curta (por volta de um segundo e meio para uma Mão de 3), para que o suspense não vire espera.
7. Como jogador, quero que a revelação não se repita quando o ouro ou o Tabuleiro mudam com a Mão já aberta, para que a animação só marque cartas novas.
8. Como jogador, quero que as opções de Aprimoramento e de Especialização também desvirem uma a uma, para que subir de nível seja um evento.

### Ficha

9. Como jogador, quero passar o mouse num Lote ocupado e ver uma Ficha do que há nele, para entender meu Tabuleiro sem decorar regras.
10. Como jogador, quero que a Ficha espere um instante antes de aparecer, para que ela não pisque enquanto passo o mouse pelo Tabuleiro.
11. Como jogador, quero que a Ficha funcione no Planejamento e na Batalha, para conferir meus efeitos enquanto as tropas lutam.
12. Como jogador, quero que o clique continue servindo para Mover, para que a Ficha não atrapalhe o que já sei fazer.
13. Como jogador, quero que, numa Melhoria, a Ficha destaque a Área de influência, para ver o alcance dela depois de posicionada.
14. Como jogador, quero que, numa Melhoria, as construções afetadas fiquem contornadas, para ver quem está ganhando o efeito.
15. Como jogador, quero que a Ficha da Melhoria mostre nome, formato, efeito e quantas construções afeta, para avaliar se ela está bem posicionada.
16. Como jogador, quero que a Ficha de uma construção mostre o Nível, o Aprimoramento, a Especialização e a Lendária, para lembrar o que escolhi.
17. Como jogador, quero ver os efeitos que uma construção recebe somados por atributo, para entender o total quando várias Melhorias se combinam.
18. Como jogador, quero ver a origem de cada efeito (por exemplo, "Dano +50% Forja ×2"), para saber o que está fazendo diferença.
19. Como jogador, quero que os Decretos que mudam o Esquadrão ou a construção apareçam na mesma lista, para ver o efeito real de Recrutamento, Vanguarda ou Fúria ali.
20. Como jogador, quero que os Decretos de economia fiquem fora da Ficha, para que ela mostre só o que afeta aquela construção.
21. Como jogador, quero que os Lotes de onde vêm os efeitos fiquem destacados enquanto olho a construção, para enxergar as combinações no Tabuleiro.

### Aprimoramento

22. Como jogador, quero escolher 1 entre 2 Aprimoramentos quando uma construção chega ao nível 2, para que subir de nível seja uma decisão e não só números.
23. Como jogador, quero que as duas opções sejam sorteadas de um conjunto de 3 da construção, para que runs diferentes ofereçam escolhas diferentes.
24. Como jogador, quero que as opções sorteadas não mudem se eu fechar e reabrir a tela ou se o Tabuleiro mudar, para que não dê para trocar o sorteio.
25. Como jogador, quero que Mercado e Alojamento também tenham Aprimoramento, para que todas as construções tenham pelo menos uma escolha.
26. Como jogador, quero que a escolha bloqueie a Batalha até ser feita, como a Especialização, para não esquecer de escolher.
27. Como jogador, quero ver o efeito do Aprimoramento no Esquadrão, na Torre ou na economia já na Batalha seguinte, para sentir a escolha.
28. Como jogador, quero que o Alojamento com área em Anel passe a afetar os 8 Lotes em volta, para abrir combinações novas de posicionamento.

### Especializações

29. Como jogador, quero escolher 1 entre 3 Especializações no nível 3, para ter mais caminhos de build.
30. Como jogador, quero que o Quartel possa virar Guarda real, com Peso muito maior, para vencer o Choque de linhas na força.
31. Como jogador, quero que a Lançaria possa virar Caçadores, que perseguem Corredores e causam dano dobrado neles, para ter resposta à Facção Amarela.
32. Como jogador, quero que a Arquearia possa virar Flechas de caça, em que os abates dos arqueiros dão ouro extra, para combinar com Tesouraria e Espólio de guerra.
33. Como jogador, quero que o Monastério possa virar Relicário, em que a morte de um monge vale o Mártires em dobro e, sem o Decreto, cura um pouco em volta, para que a Especialização brilhe com o Decreto sem ser inútil sem ele.
34. Como jogador, quero que a Torre possa virar Torre de vigia, com dano dobrado em Sitiantes, para ter resposta à Facção Roxa e ao chefe.

### Lendárias e Fusões

35. Como jogador, quero que reunir os Ingredientes de uma Fusão faça a próxima Mão trazer a Lendária garantida, para sentir que mereci a carta pela combinação que montei.
36. Como jogador, quero que a Lendária entre como uma 4ª carta, para não perder nenhuma das 3 cartas normais.
37. Como jogador, quero que a Lendária fique na Mão se eu trocar a Mão, para não perdê-la por acidente.
38. Como jogador, quero que a Lendária recusada (Batalha começou sem ela ser jogada) tenha chance alta de voltar nas Mãos seguintes, para poder pegá-la quando tiver ouro.
39. Como jogador, quero que a Lendária custe mais que uma Rara, mas caiba no ouro típico daquela fase, para que pegá-la seja possível e ainda assim uma decisão.
40. Como jogador, quero jogar a Lendária sobre o Ingrediente do Tabuleiro e ver o Ingrediente se transformar, para sentir a evolução.
41. Como jogador, quero que a construção transformada mantenha Nível, Aprimoramento e Especialização e some o efeito Lendário, para que transformar nunca pareça perda.
42. Como jogador, quero que, com mais de um Ingrediente igual, o Tabuleiro destaque só os Lotes válidos e eu escolha onde jogar, para decidir qual construção evolui.
43. Como jogador, quero que os Decretos usados como Ingrediente continuem valendo, para que a Fusão não me tire nada.
44. Como jogador, quero que cada Lendária saia no máximo uma vez por run, para que ela continue sendo um evento.
45. Como jogador, quero que uma construção como Ingrediente precise do nível 3 com qualquer Especialização, para que a receita seja alcançável sem exigir um caminho exato.
46. Como jogador, quero que Legião dos Mártires faça as tropas no Anel do Cemitério voltarem até 3 vezes por Batalha, para que a combinação com Morte explosiva vire uma máquina de explosões.
47. Como jogador, quero que Chuva eterna transforme cada disparo da Arquearia numa rajada de 3 flechas, para sentir o poder da combinação com o Farol.
48. Como jogador, quero que Fortaleza de ferro faça os guerreiros devolverem parte do dano recebido, para que a combinação com a Muralha puna quem ataca a linha.
49. Como jogador, quero que a Catedral cure todas as tropas num pulso periódico, para que a combinação com o Altar sustente o exército inteiro.
50. Como jogador, quero que o Tesouro do Rei tire o teto dos Juros, para que a combinação econômica seja absurda como o pilar do jogo pede.
51. Como jogador, quero que as receitas sejam secretas na primeira vez, para descobrir combinações sozinho.
52. Como jogador, quero que, quando falta só um Ingrediente de uma Fusão ainda não descoberta, a carta desse Ingrediente apareça na Mão com um leve brilho roxo e sem texto, para ter uma pista sem receber a receita pronta.
53. Como jogador, quero que uma Fusão descoberta fique guardada no Perfil, para não precisar redescobri-la.
54. Como jogador, quero que, depois de descoberta, as cartas de Ingrediente digam "Combina com <Lendária>", para planejar a build em runs seguintes.
55. Como jogador, quero que a Lendária tenha visual próprio (roxo, como as Relíquias Lendárias), para reconhecê-la de relance.

### Desenvolvimento

56. Como desenvolvedor, quero cenários no `Sim` cobrindo Fusão, Aprimoramento e as Especializações novas, para que regras de jogo não quebrem em silêncio.
57. Como desenvolvedor, quero preços, chances, bônus de Aprimoramento, efeitos de Especialização e de Lendária no `Balance`, para ajustar a sensação sem mexer nas regras.
58. Como desenvolvedor, quero demos de captura para revelação, Ficha, Aprimoramento e Lendária, para conferir o visual com `JUEGO_SCREENSHOT`.

## Implementation Decisions

- **Vocabulário**: Aprimoramento, Ficha, Raridade, Fusão, Ingrediente e Lendária já estão no glossário. Nos identificadores de código, sugere-se `Refinement` (Aprimoramento), `Fusion` (Fusão), `Rarity::Legendary` e "sheet" para a Ficha.
- **Assuntos tocados**: `cards` (raridade, sorteio da Mão, Fusões, cartas Lendárias), `board` (níveis, Aprimoramento, Especializações, efeitos recebidos), `units` (efeitos de Especialização e de Lendária na Batalha), `economy` (ouro de abate, Juros sem teto), `meta` (Fusões descobertas no Perfil), `ui` (revelação, telas de escolha, Ficha) e `core` (números no `Balance`). Nenhum assunto novo é criado.
- **Revelação**:
  - Uma função pura diz, para cada carta e instante desde a abertura da Mão: qual lado aparece (verso ou frente), a escala horizontal do giro e a intensidade do brilho de raridade. Começo escalonado por posição, giro em duas metades (verso encolhendo, frente crescendo) e pulso de brilho que decai depois de desvirar.
  - Outra função pura decide se uma Mão é nova comparando a anterior com a atual. É nova se o contador de trocas mudou ou se algum espaço passou a ter uma carta diferente da que tinha. Jogar uma carta, que esvazia o espaço, não é Mão nova.
  - A Mão é reconstruída sempre que ouro, Tabuleiro ou seleção mudam, então o instante de abertura fica num recurso, e as cartas reconstruídas continuam a animação a partir dele em vez de recomeçar.
  - O verso é uma camada por cima da carta, que some ao virar. Cliques em cartas ainda viradas são ignorados.
  - A Lendária desvira por último e tem uma pausa de suspense: tremor da carta, feixe roxo e tremor de câmera usando o tremor de câmera que já existe.
  - Usar tempo real, para a velocidade da Batalha não afetar a animação.
  - As telas de escolha (Aprimoramento e Especialização) usam a mesma função de pose a partir do instante em que abrem.
- **Ficha**:
  - Uma função pura monta o conteúdo da Ficha a partir do Tabuleiro, dos Decretos e do `Balance` para um Lote.
  - Numa Melhoria, devolve nome, formato, efeito, os Lotes da área e as construções afetadas.
  - Numa construção, devolve a identidade (tipo, Nível, Aprimoramento, Especialização, Lendária) e a lista de efeitos recebidos agrupados por atributo: soma, origens com contagem e os Lotes de origem.
  - A soma reaproveita o cálculo de bônus de Melhoria que já alimenta o Esquadrão, para que a Ficha nunca mostre um número diferente do aplicado.
  - Decretos entram só se mudam o Esquadrão ou a construção (Recrutamento, Vanguarda, Fúria, Pacto de sangue, Morte explosiva, Mártires). Os de economia (Espólio de guerra, Usura) ficam de fora.
  - O destaque usa o mesmo mecanismo de destaque de Lotes que a Mão já usa para a Área de influência.
  - A Ficha aparece depois de ~0,3 s parado sobre o Lote, some ao sair e não aparece enquanto uma carta da Mão estiver selecionada nem durante o Mover.
- **Aprimoramento**:
  - Cada construção tem um conjunto fixo de 3 Aprimoramentos, os da tabela do GDD.
  - Ao chegar ao nível 2, sorteiam-se 2 com o gerador da run, e o par fica guardado na construção. Assim, reabrir a tela ou mexer no Tabuleiro não muda o sorteio.
  - Uma construção de nível 2 ou mais sem Aprimoramento escolhido fica pendente. Enquanto houver pendência, a Batalha fica bloqueada, como acontece hoje com a Especialização.
  - Se houver as duas pendências, a de Aprimoramento vem antes.
  - A escolha é uma mensagem como a de Especialização.
  - Os bônus entram nos mesmos cálculos de atributo do Esquadrão e da Torre, e os de economia (renda, teto de Juros, ouro por abate) nos cálculos de economia. A área em Anel do Alojamento troca o formato da área dele.
  - A tela de escolha atual é generalizada para servir às duas escolhas, mudando título, opções e quantidade de cartas (2 ou 3).
- **3ª Especialização**:
  - Entra uma opção a mais nas opções de cada construção que tem Especialização. Mercado e Alojamento continuam sem.
  - **Guarda real**: multiplica o Peso dos guerreiros.
  - **Caçadores**: os lanceiros podem perseguir Corredores (exceção à regra de que tropas não perseguem Corredores) e causam dano dobrado neles.
  - **Flechas de caça**: soma ouro extra aos abates feitos por arqueiros desse Esquadrão.
  - **Relicário**: a morte de um monge dispara o efeito do Mártires duas vezes e, sem o Decreto, uma cura pequena em volta.
  - **Torre de vigia**: dano dobrado em Sitiantes.
- **Fusões e Lendárias**:
  - **Catálogo**: as 5 receitas ficam numa tabela de dados (Lendária, Ingredientes, Ingrediente transformado). As Lendárias são 5 cartas novas no catálogo, com raridade Lendária e o tipo do Ingrediente que transformam.
  - **Raridade**: `Rarity` ganha `Legendary`, que fica fora do sorteio de raridade e do contador de azar (ADR 0001).
  - **Receitas completas**: uma função pura recebe o Tabuleiro e os Decretos e devolve as Fusões completas e as que estão a exatamente 1 Ingrediente.
    - Um Ingrediente de construção exige nível 3; se a construção tem Especialização, ela precisa estar escolhida (qualquer uma). Isso vale também para o Mercado no Tesouro do Rei.
    - Melhorias e Decretos só precisam estar presentes.
  - **Estado da run**: guarda, por Fusão, se ela já foi oferecida e se já foi jogada. Uma Fusão jogada nunca mais é oferecida.
  - **Sorteio**:
    - Na primeira Mão depois de uma Fusão ficar completa, a Lendária entra garantida como carta extra.
    - Depois disso, enquanto não for jogada e continuar completa, entra com a chance do `Balance` (~30%) a cada Mão.
    - No máximo uma Lendária por Mão; se duas Fusões completarem juntas, a outra fica para a Mão seguinte.
    - A Lendária presente na Mão é preservada na troca de Mão, e as outras cartas são trocadas normalmente.
  - **Preço**: o preço da Lendária vem do `Balance`, acima do da Rara.
  - **Jogar**:
    - A Lendária só pode ser jogada sobre um Lote com o Ingrediente transformado, e o Tabuleiro destaca esses Lotes.
    - Numa construção, ela grava a Lendária na construção, que mantém Nível, Aprimoramento e Especialização. Numa Melhoria (Cemitério), grava a Lendária na Melhoria daquele Lote.
    - Decretos usados como Ingrediente continuam ativos.
  - **Descoberta**:
    - Uma Fusão é descoberta quando a Lendária aparece numa Mão. A descoberta fica no Perfil, com o mesmo formato de arquivo e a mesma compatibilidade com Perfis antigos que as Relíquias têm.
    - Antes da descoberta, uma carta que é o Ingrediente que falta para uma Fusão completa a menos de 1 aparece com brilho roxo leve e sem texto.
    - Depois da descoberta, cartas de Ingrediente mostram "Combina com <Lendária>" enquanto a Lendária ainda não tiver sido jogada na run.
  - **Efeitos** (números no `Balance`):
    - **Legião dos Mártires**: eleva para 3 as voltas por Batalha no Anel do Cemitério.
    - **Chuva eterna**: cada disparo da Arquearia vira uma rajada de 3 flechas.
    - **Fortaleza de ferro**: os guerreiros devolvem uma fração do dano recebido a quem atacou.
    - **Catedral**: pulso periódico de cura em todas as tropas.
    - **Tesouro do Rei**: Juros sem teto.
  - **Visual**: a Lendária usa o roxo das Relíquias Lendárias no brilho e no destaque. A construção transformada ganha um tom ou brilho que a diferencia no Tabuleiro.
- **Sistemas finos**: sorteio de Aprimoramento, receitas, oferta de Lendária, conteúdo da Ficha, pose da revelação e detecção de Mão nova ficam em funções livres testadas no próprio arquivo. Os sistemas Bevy só aplicam o resultado, como pede o CLAUDE.md.
- **Demos de captura**:
  - `reveal`: Mão no meio da revelação, com uma Rara;
  - `sheet`: Ficha de uma construção com várias Melhorias;
  - `refine`: tela de Aprimoramento;
  - `legendary`: Mão com uma Lendária revelada.
  - As demos existentes que capturam a Mão (`hand`, `upgrades`, `discard`) devem capturar com a revelação já terminada.

## Testing Decisions

- **Um bom teste** verifica comportamento visível no jogo ou o resultado de uma regra pura. Não verifica componentes internos, nomes de sistemas ou a ordem dos sistemas.
- **Camada principal, cenários no `Sim`**:
  - completar os Ingredientes de uma Fusão faz a próxima Mão ter uma 4ª carta, que é a Lendária;
  - trocar a Mão mantém a Lendária;
  - começar a Batalha sem jogá-la a retira da Mão;
  - depois de jogada, ela nunca mais aparece na run;
  - jogar a Lendária sobre o Ingrediente mantém Nível, Aprimoramento e Especialização e aplica o efeito (por exemplo, Legião dos Mártires faz uma tropa voltar mais de uma vez);
  - a Lendária é recusada num Lote que não tem o Ingrediente;
  - chegar ao nível 2 deixa uma escolha de Aprimoramento pendente, a Batalha fica bloqueada, e escolher libera a Batalha e aplica o bônus ao Esquadrão;
  - o par sorteado de Aprimoramentos não muda entre quadros nem com mudanças no Tabuleiro;
  - cada Especialização nova tem efeito visível na Batalha: a Guarda real vence um choque de Peso antes empatado, os Caçadores alcançam e matam um Corredor, as Flechas de caça rendem mais ouro por abate, o Relicário cura ao morrer um monge, e a Torre de vigia mata um Sitiante mais rápido;
  - descobrir uma Fusão grava a descoberta no Perfil.
- **Camada secundária, funções puras**:
  - receitas completas e a 1 Ingrediente, incluindo o nível 3 com e sem Especialização;
  - oferta de Lendária (garantida, chance, uma por Mão, nunca depois de jogada);
  - sorteio de 2 entre 3 Aprimoramentos, sempre distintos e só do conjunto da construção;
  - conteúdo da Ficha: soma por atributo, origens com contagem, Decretos de economia fora, e Melhoria com a área e as construções afetadas;
  - pose da revelação em instantes-chave (antes do começo, meio do giro, depois, ordem escalonada, Lendária por último);
  - detecção de Mão nova (troca, nova rodada, carta jogada não conta);
  - ida e volta do Perfil com Fusões descobertas, e leitura de Perfil antigo sem esse campo.
- **Prior art**:
  - os testes de Especialização no `Sim` (escolher Especialização por mensagem e conferir o efeito na Batalha);
  - os testes de sorteio da Mão (participação por raridade, contador de azar, peso de sinergia);
  - os testes de bônus de Melhoria por área;
  - os testes de ida e volta do arquivo do Perfil;
  - os testes de funções puras das views (rótulos, cliques de carta, Lotes válidos).
- **Testes atuais**:
  - os que fixam "Especialização entre 2 opções" ou "Rarity tem 3 valores" devem ser atualizados, não apagados;
  - o teste de participação por raridade continua valendo, porque a Lendária fica fora do sorteio.

## Out of Scope

- Variações e combinações de inimigos (registrado em *Depois do MVP* no GDD).
- Novos tipos de carta, unidades, construções ou sprites. Feixe, brilho e transformação usam tingimento e o `Particle FX` do pacote.
- Som e música.
- Mais de 5 Fusões e balanceamento fino. A spec fixa a forma das regras, e os valores iniciais vão para o `Balance`.
- Pular a animação de revelação ou configurar a velocidade dela.
- Ficha de unidades na Batalha (passar o mouse numa tropa ou num inimigo).
- Mudanças em Casas, Relíquias ou Brasões para interagir com Aprimoramentos ou Fusões.

## Further Notes

- As decisões vieram de um grilling com o usuário, em 5 rodadas e 30 perguntas, todas aceitas como recomendadas. Estão registradas em `GLOSSARY.md`, `docs/GDD.md` e `docs/adr/0001-lendaria-so-por-fusao.md`.
- Ordem de entrega combinada: revelação → Ficha → Aprimoramento → 3ª Especialização → Lendárias por Fusão.
  - A Ficha vem cedo porque as entregas seguintes acrescentam efeitos que o jogador precisa enxergar.
  - A pausa de suspense da Lendária, na revelação, só pode ser vista de verdade depois da última entrega. Até lá, ela fica pronta e testada na função de pose.
- O Perfil hoje é gravado no fim da run. Uma Fusão descoberta numa run abandonada no meio não é lembrada, o que é aceitável nesta spec.
- Esclarecimento sobre o GDD: o Mercado como Ingrediente do Tesouro do Rei também pede nível 3, seguindo a regra geral de construções como Ingrediente.
