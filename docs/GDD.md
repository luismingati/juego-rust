# GDD

Documento de design do jogo. Os termos seguem o [`GLOSSARY.md`](../GLOSSARY.md). Aqui ficam a intenção e as regras. Números (custos, vida, dano, orçamentos) ficam no `Balance` do código, e o catálogo completo de cartas fica em `src/cards/`.

## 1. Visão

Jogo 2D medieval de construção de reino com cartas e batalhas automáticas. Cada rodada tem três momentos:

1. o jogador recebe uma Mão de cartas e monta o Tabuleiro de construções ao lado do castelo;
2. as tropas saem das construções e enfrentam sozinhas a Onda;
3. o jogador recebe ouro e escolhe o próximo inimigo.

**Pilar central:** o jogador deve se sentir um gênio por descobrir uma combinação que parece quebrar o jogo. Combinações absurdas são permitidas e desejadas. Os limites existem só para evitar travamentos: teto de tropas vivas e de reações em cadeia por quadro.

- Desktop, mouse e teclado. Rust + Bevy, assets Tiny Swords (Free Pack).
- Run de 15–25 min até a Vitória, na rodada 15, e Reinado opcional depois dela.
- **Vitória**: derrotar o chefe da rodada 15. É um marco: vale mesmo que o castelo caia depois. **Derrota**: o castelo chega a zero antes da Vitória.

## 2. Estrutura da run

```
Run = 15 × Rodada → Vitória → Reinado (opcional)
Rodada = Planejamento → Batalha → Espólio
```

**Início**: castelo, Tabuleiro 3×3 com um Quartel nível 1 e ouro para a primeira jogada.

**Planejamento** (sem cronômetro)
- Sai uma Mão de 3 cartas.
- O jogador joga quantas o ouro permitir.
- Trocar a Mão custa ouro, e o preço sobe a cada troca na mesma rodada.
- A Reserva guarda 1 carta fora da Mão, ou 2 com a Obra Segunda Reserva. Guardar é grátis. A carta fica lá entre as rodadas e é jogada em qualquer Planejamento pelo preço normal, pago ao jogar.
- O botão "Batalhar" descarta o que sobrou na Mão e começa a Batalha. A Reserva não é descartada.
- A prévia da Onda (facção, composição, chefe ou elite, e o Embargo anunciado) fica visível o tempo todo.

**Batalha** (automática)
- Cada construção de tropa gera seu Esquadrão ao lado do Tabuleiro. As tropas avançam para o campo à direita e lutam sozinhas.
- O jogador só usa Poderes (teclas 1–4) e controla a velocidade (1×/2×/4×).
- Inimigos que chegam ao castelo o atacam.
- Termina quando um dos lados é eliminado:
  - **Onda eliminada**: vitória da rodada.
  - **Tropas eliminadas** com inimigos vivos: o castelo sofre **Vazamento**, proporcional ao valor dos inimigos restantes, e a rodada acaba.
- O castelo em zero encerra a run.
- **Exaustão**: garante que toda Batalha termina. Começa 90 s de tempo de jogo depois do Grito, em qualquer rodada, acompanha a velocidade da Batalha e mostra um aviso na tela.
  - A cura e a geração de Escudo param nos dois lados.
  - A cada segundo, tropas e inimigos perdem uma fração da vida máxima: 1% no primeiro segundo e +0,5 ponto a cada segundo seguinte. Quem está de vida cheia cai em menos de 20 s. A perda ignora o Escudo e as reduções de dano.
  - O Chefe não perde vida.
  - Quem morre de Exaustão não conta como abate de ninguém, não paga ouro, não dispara explosões nem outros efeitos de morte e não volta pelo Cemitério nem pela Legião.
  - Se os dois lados caem ao mesmo tempo, a Onda conta como eliminada: vitória da rodada, sem Vazamento.

**Espólio** (jogo pausado)
- Ouro da rodada: renda fixa, abates e Juros (+1 a cada 10 guardados, com teto).
- O teto de Juros é 5 + o número da rodada (6 na rodada 1, 20 na 15). Usura, o Cofre real do Mercado, a Casa da Moeda e a Bolsa do Usurário somam ao teto, o Pacto do Avarento dobra os Juros e o teto, e o Tesouro do Rei tira o teto.
- Relatório da Batalha: dano causado e abates por construção, com uma linha do Castelo se houver Torreão.
- Escolha do inimigo: as três facções (Vermelha, Amarela e Roxa, nessa ordem) para a próxima rodada, cada uma com composição, Traços e prêmio.
  - Para a rodada 2, as três vêm sem Traço. Da rodada 3 à 8, as opções têm 0, 1 e 1 Traços; da 9 em diante, 0, 1 e 2. Qual facção recebe cada quantidade é sorteado, e os Traços de opções diferentes são diferentes.
  - O prêmio vem do número de Traços: sem Traço, ouro pequeno (10 + 2 por rodada); com 1 Traço, um entre ouro maior (20 + 2 por rodada), carta Rara garantida na próxima Mão e reparo de 40% do castelo; com 2 Traços, um entre Decreto aleatório grátis e "Expandir território" grátis.
  - Um prêmio que não pode ser entregue não entra no sorteio (reparo com o castelo inteiro, expansão com o Tabuleiro 5×5).
  - O ouro é pago no Espólio da Onda escolhida. A Rara, o reparo, o Decreto e a expansão chegam no começo do Planejamento seguinte, antes da Onda escolhida. Se na entrega o prêmio não puder mais ser dado, vira o ouro maior. A Rara nunca ocupa o lugar de uma Lendária na Mão.
- Nas rodadas 5 e 10 (elite), nas de chefe (15 e, no Reinado, a cada 5) e nas de revanche, a facção é fixa e não há escolha: a tela mostra uma carta só, com "Continuar" (ver [Embargo e Arca](#embargo-e-arca)).

**Escolha pós-elite**
- Vencer a Onda de elite das rodadas 5 e 10 (eliminar a Onda; sobreviver só com Vazamento não conta) dá 1 Decreto grátis, escolhido entre 3, e uma Arca (ver [Embargo e Arca](#embargo-e-arca)).
- Os 3 Decretos são diferentes entre si e podem repetir um que o jogador já tem: Decretos acumulam.
- A escolha abre no Planejamento seguinte (rodadas 6 e 11), com as opções desvirando como a Mão, e a Batalha fica bloqueada até ela ser feita. O Decreto escolhido vale na hora.
- As opções são sorteadas uma vez, ao vencer, e não mudam se a tela for reaberta.
- As escolhas pendentes abrem uma de cada vez: Decreto, Arca, Aprimoramento, Especialização e Doutrina. Uma escolha fora da vez é recusada. Até a Arca, nada mais pode ser feito no Planejamento; as outras só travam o "Batalhar".

**Traço permanente e Decreto do chefe**
- Derrotar um chefe e seguir reinando cobra um Traço e dá um Decreto. As opções são sorteadas ao entrar no Espólio do chefe e a escolha abre no Planejamento seguinte, bloqueado até tudo ser respondido, nesta ordem: Traço permanente, Decreto, Arca, Aprimoramento, Especialização, Doutrina. Encerrar na tela de Vitória não abre nenhuma.
- O Traço permanente é 1 entre 2 diferentes que ainda não são permanentes, e já vale para a Onda daquele Planejamento. A run guarda até 3; com 3, só o Decreto aparece.
- O Decreto segue as regras da escolha pós-elite.
- Os Chefes do Reinado, também numa revanche, dão ainda uma Arca. O primeiro Chefe não dá.

**Vitória e Reinado**
- Matar um chefe encerra a Batalha na hora, com o golpe final em câmera lenta. Durante a câmera lenta o castelo não cai, e a escolta que sobrou larga a luta e foge para leste: não ataca, não pode ser ferida, não paga ouro e não conta como abate.
- No primeiro chefe, a Vitória, o Brasão e os marcos são gravados no golpe, e a tela de Vitória oferece "Encerrar" ou "Continuar reinando". Nos seguintes, a run vai direto ao Espólio.
- Encerrar termina a run e entrega o Tributo. Continuar abre o Espólio do dia do chefe, com o ouro e a escolha de Facção da rodada 16.
- O Reinado dura até o castelo cair ou até "Encerrar reinado", na Pausa, que só aparece depois da Vitória.
- O fim da run grava uma vez a run jogada e o recorde (o maior dia alcançado) e entrega um único Tributo. Fechar o jogo no Reinado mantém a Vitória e perde o recorde e o Tributo.
- **Revanche**: se as tropas caem e o castelo aguenta, o mesmo chefe volta na rodada seguinte com a vida exata que sobrou, até ele ou o castelo cair. Vem junto da Onda normal da rodada, da Facção Preta, sem escolha no Espólio.
  - A vida máxima do chefe continua a da primeira Batalha: só a Onda cresce com a rodada. A prévia mostra "O Conquistador volta com 38% da vida!".
  - Vencer uma Onda sem derrotar o chefe nunca dá a Vitória; ela sai na rodada em que ele cair, 16 ou depois.
  - Enquanto ele viver, nenhum outro chefe aparece. A rodada seguinte à queda é sempre de respiro.

**Pausa**: Esc pausa a qualquer momento.

### Calendário da run

| Dia | Onda | No começo do dia |
|---|---|---|
| 1 | Fixa | Presságio |
| 2, 4, 7, 9 | Normal | Nada novo |
| 3 | Normal | Audiência; anúncio do Embargo do dia 5 |
| 5 | Elite | Embargo |
| 6 | Respiro | Decreto e Arca |
| 8 | Normal | Audiência; anúncio do Embargo do dia 10 |
| 10 | Elite | Embargo; a marca da Vidente age |
| 11 | Respiro | Decreto e Arca |
| 12 | Normal | Anúncio do Chefe |
| 13 | Normal | Audiência |
| 14 | Respiro | Nada novo |
| 15 | Chefe | Vitória, se ele cair |

- **Reinado**, sem revanche, em ciclos de 5 dias: dia 16, respiro com Traço permanente e Decreto (a partir do 21, também a Arca); dia 17, anúncio do Chefe e do Embargo dele; dia 18, Audiência; dia 20, Chefe.
- **Ordem no mesmo dia**: primeiro o automático (prêmios do Espólio, marca da Vidente e anúncios). Depois as escolhas, uma de cada vez: Presságio, Audiência com o que o Pacto pedir, Traço permanente, Decreto, Arca, Aprimoramento, Especialização, Doutrina.
- **O que trava**: até a Arca, nada mais pode ser feito no Planejamento antes da resposta. Aprimoramento, Especialização e Doutrina só travam o "Batalhar".
- **Duração**: a run até a Vitória fica em 15–25 min. Só uma pessoa mede isso, porque o bot não gasta tempo pensando. Se passar de 25 min, a primeira a sair é a Audiência do dia 13.

### Presságios

- No dia 1, antes da primeira Mão, o jogador escolhe 1 entre 3 Presságios sorteados dos liberados, ou recusa. Não há cartas até a resposta. É um por run e vale até o fim dela. Recusar deixa a run igual à de quem nunca foi perguntado.

| Presságio | Regra | Liberado |
|---|---|---|
| Febre do ouro | Cada vez que o ouro ganho com abates soma 30% do que a Onda paga sem bônus, as tropas têm +50% de cadência por 5 s; os tempos se somam | Sempre |
| Maré | A partir do Grito, a cadência das tropas alterna +30% por 10 s e −30% por 10 s, até o fim da Batalha | Sempre |
| Primogênitos | De cada tipo de construção de tropa, a de maior nível gera Esquadrão ×1,2, e as outras geram um quarto | Sempre |
| Sem volta | +1 carta por Mão, e trocar a Mão não existe mais | Sempre |
| Olhos vendados | A composição da Onda, os Traços e o nome do Chefe ficam escondidos; o prêmio do Espólio vem em dobro | Sempre |
| Segunda vida | As tropas têm metade da vida, e cada uma volta uma vez por Batalha | 1ª Vitória |
| Reino pequeno | O Tabuleiro fica em 3×3 até o fim da run; os níveis pagos custam 60% do preço | Chegar ao dia 20 |
| Tempestade | Começa com um Poder aleatório; cada Poder recupera 1 uso a cada 30 s de Batalha, até o máximo dele; as tropas têm −20% de dano | Vencer no Brasão I ou maior |

- **Liberação**: vale o que já está no Perfil, então quem já passou pelo marco começa com o Presságio liberado.
- **Febre do ouro**: o valor do dia aparece na tela, arredondado para cima e com mínimo de 1. Os bônus de ouro por abate não mudam esse valor, mas ajudam a juntar mais rápido. Onda Miserável não paga, então não ativa.
- **Maré**: só afeta as tropas e continua na Exaustão. Um aviso mostra a fase. A fase baixa atrasa o próximo golpe, mas não segura o que já está pronto.
- **Primogênitos**: no empate de nível, vale a mais antiga. As contas arredondam para cima (de 3 tropas, 4 na primogênita e 1 nas outras). O dobro da Gêmea e o da Cidadela vêm antes, e o teto de tropas vivas corta depois, virando Força extra. A primogênita tem a marca "×1,2" no Tabuleiro.
- **Sem volta**: não é oferecido com o Mapa do Batedor equipado, e a Venda rápida do Mercador não aparece na Audiência.
- **Olhos vendados**: continuam à mostra a Facção, a quantidade de Traços, os Traços permanentes e o Embargo. Dobra o que a opção do Espólio promete: ouro, Raras, reparo, Decretos ou expansões. A expansão que não cabe vira ouro. O Decreto fixo depois da elite e a carta de Facção não dobram, e essa carta não ocupa o lugar de nenhuma das duas Raras. O Pacto que sorteia Traços mostra só quantos vêm.
- **Segunda vida**: soma com o Cemitério.
- **Reino pequeno**: "Expandir território" não sai em lugar nenhum, nem na Mão, nem no Espólio, nem na Audiência. Sem expansão, não há Terrenos. Não é oferecido com as Terras Férteis equipadas.
- **Tempestade**: o máximo de cada Poder é o do dia, com a regra das cópias de Poder, e o que um Pacto ou um Embargo tira não volta com a recarga.

### Audiência

Um visitante oferece dois Pactos, cada um com um ganho e um custo, e o jogador aceita um ou recusa.

- Abre no começo do Planejamento das rodadas 3, 8 e 13 e, no Reinado, a cada 5 rodadas a partir da 18. O Segundo amanhecer empurra só as que ainda não abriram.
- Não abre em dia de revanche nem no dia da recompensa de um Chefe: espera o primeiro dia livre. Se outra vencer enquanto isso, as duas viram uma só. Assim, nunca cai em dia de Chefe.
- Um visitante, sorteado entre 10, oferece 2 Pactos. O jogador aceita um ou recusa; recusar não custa nada.
- O mesmo visitante não volta na mesma run. Se todos já tiverem vindo, num Reinado longo, a lista recomeça sem a Vidente.
- A Vidente só pode vir na primeira Audiência, com 1 chance em 3. Os outros podem vir em qualquer uma.
- Um Pacto que não pode ser cumprido não é oferecido (por exemplo, Traço permanente com 3 já escolhidos), e o visitante aparece só com o outro. Se nenhum dos dois couber, ele não é sorteado e continua disponível; quando só sobrarem visitantes assim, a lista recomeça.
- As regras da run também contam:
  - **Moeda sem Juros**: os dois Pactos do Agiota não cabem, e ele não vem.
  - **Sem lei**: não cabem o Decreto da Bruxa, a Égide da Abadessa e o Traço permanente do Arauto.
  - **Reino de vidro**: a cura da Abadessa não cabe. A Bruxa ainda pode cobrar a parte da vida do castelo dela.
  - **Peso do ouro**: o ouro gasto num Pacto baixa o limite do golpe na hora.
- A tela mostra o ganho e o custo de cada Pacto. "Ver o reino" a guarda para olhar o Tabuleiro e a Onda, sem jogar nada, e "Voltar à Audiência" a traz de volta.
- O Pacto sem alvo vale no clique. O que pede alvo mostra os passos no Tabuleiro ou em cartas, um de cada vez, e só vale depois de "Confirmar"; "Voltar" desfaz um passo e mostra a mesma oferta.
- O que o Pacto muda por um tempo ou para sempre fica numa lista na tela, com o visitante, o efeito e o prazo.
- "Próxima Onda" e "próxima Batalha" são as do próprio dia, já escolhidas. "Próxima Mão" é a do Planejamento seguinte.
- Uma Onda continua com no máximo 5 Traços. Um Pacto que soma Traço só é oferecido se houver Traço para somar.

| Visitante | Pacto 1 | Pacto 2 |
|---|---|---|
| A Bruxa | Uma Melhoria sem Selo, à escolha, ganha o Selo Gêmea; o castelo perde 20% da vida máxima | Decreto aleatório grátis; a próxima Onda ganha 1 Traço |
| O Mercador | Paga 40 de ouro; a próxima Mão traz 2 Raras | Recebe 80 de ouro; trocar a Mão custa o dobro por 3 rodadas |
| O Agiota | Recebe 100 de ouro; sem Juros por 3 rodadas | Entrega todo o ouro; +10 no teto de Juros, para sempre |
| O Mestre de obras | Uma construção à escolha sobe 2 níveis; outra, sorteada, é demolida sem devolução | "Expandir território" grátis; a próxima Obra custa o dobro |
| O Desertor | +2 tropas num Esquadrão à escolha, para sempre; a próxima Onda vem com +30% de orçamento | Poder aleatório grátis; todos os Poderes têm 1 uso a menos na próxima Batalha |
| A Abadessa | Cura o castelo inteiro; os monges não curam na próxima Batalha | Égide grátis; a próxima Onda é Profana |
| O Ferreiro | Paga 150 de ouro; uma construção sem Selo ganha Dourada, Gêmea ou Fincada, à escolha | Tropas com +10% de dano e −10% de vida, para sempre |
| O Arauto | A próxima Onda ganha 2 Traços e paga ouro em triplo | Escolhe um Traço permanente agora e ganha 1 Decreto entre 3 |
| A Vidente | Marca 2 Lotes; no dia 10, a construção que estiver em cada um sobe 1 nível | Marca 1 Lote; no dia 10, a construção que estiver nele tem o dobro de tropas, para sempre |
| O Embaixador | Paz: uma Facção à escolha não aparece mais, nem as cartas do conjunto dela | Guerra: uma Facção à escolha vem sempre com 1 Traço a mais, e vencê-la sempre dá uma carta do conjunto dela |

- **Vidente**: ela sorteia os Lotes e os mostra antes de o jogador aceitar. A marca age no começo do Planejamento do dia 10, antes da elite, e se perde se o Lote estiver vazio ou com Melhoria.
  - O nível a mais vale de graça também acima do 3 e abre as escolhas daquele nível.
  - O dobro de tropas fica na construção, mesmo que ela mude de Lote, dentro do teto de tropas vivas. Não faz nada numa construção sem tropas.
- **Bruxa**: o Selo Gêmea pede uma Melhoria sem Selo e um castelo com mais de 20% da vida máxima, então o Pacto nunca o derruba.
- **Embaixador**: com a Paz, o Espólio passa a ter duas opções, a sem Traço e a de mais Traços. As cartas daquela Facção que o jogador já tem continuam valendo. Na Guerra, o Traço a mais conta para o prêmio, e três valem como dois; ele nunca repete um Traço permanente nem o de outra opção, e, sem Traço livre, não entra naquele dia. A carta fica garantida mesmo assim. A Guerra vale do próximo Espólio em diante; Vazamento continua sem dar carta. Uma Facção em Guerra não pode entrar em Paz, nem o contrário.
- **Mestre de obras**: a construção sorteada para demolir aparece antes de o jogador aceitar, e ele escolhe outra para subir. O sorteio pula a Fincada e pode cair numa Lendária. Conta como Demolição para as cartas que reagem a ela. Pede pelo menos duas construções, e uma delas precisa poder ganhar os 2 níveis inteiros.
- **Ferreiro**: a Fincada só é oferecida para uma construção abaixo do nível 3, e sobe o nível na hora.
- **Mercador**: as 2 Raras seguem a regra da Rara garantida e somem na troca de Mão. A carta de Facção ocupa o lugar dela antes e não é substituída.
- **Agiota**: entregar todo o ouro pede pelo menos 50 guardados e não é oferecido com o Tesouro do Rei.
- **Abadessa**: curar o castelo só é oferecido com ele ferido. Os monges sem cura também deixam sem efeito a Relíquia caída, o Ofertório e o Relicário daquela Batalha.
- **Arauto**: os 2 Traços da Onda nunca incluem Miserável.

## 3. Tabuleiro

- O Tabuleiro é uma grade de Lotes à direita do castelo. Começa 3×3 e cresce com a carta "Expandir território", até 5×5.
- Cada "Expandir território" alterna: primeiro uma coluna a leste, depois uma linha (3×3 → 4×3 → 4×4 → 5×4 → 5×5). As construções ficam nos seus Lotes, e a parte nova traz 2 Lotes com Terreno.
- Cada Lote recebe uma construção ou uma Melhoria.
- O campo de batalha fica à direita do Tabuleiro, e os inimigos entram pela borda leste.
- Construções do Tabuleiro não bloqueiam a passagem nem são alvo de inimigos. O alvo inimigo são as tropas e o castelo.
- **Painel da construção**: no Planejamento, sem carta selecionada, clicar numa construção abre um painel com "Mover", "Subir nível" e "Demolir", com preço e ganho. Clicar numa Melhoria abre um painel só com "Demolir". Clique direito, Esc ou um clique fora fecham. Com uma carta selecionada, o clique joga a carta.
- **Mover**: uma construção pode ser trocada de Lote durante o Planejamento, pagando ouro, pelo painel ou arrastando.

### Plantas do reino

- Uma Planta é um desenho formado no Tabuleiro que dá um bônus a quem está nele. As quatro são visíveis desde a primeira run, num botão ao lado do Tabuleiro.

| Planta | Desenho | Bônus |
|---|---|---|
| Fileira | 3 ou mais construções iguais seguidas na horizontal | +40% de dano nelas; o Monastério ganha cura no lugar |
| Praça | 4 construções diferentes em 2×2 | +40% de vida nelas; a Torre ganha dano no lugar |
| Guarnição | 1 construção com 4 iguais entre si na Cruz, diferentes dela | A do meio luta 2 níveis acima |
| Pátio | 1 Melhoria com 4 construções diferentes na Cruz | A Melhoria do meio conta duas vezes |

- **Sobreposição**: uma construção pode estar em Plantas diferentes e recebe todas. A mesma Planta conta uma vez só por construção.
- **O que conta no desenho**: o tipo original da construção; nível, Selo e Lendária não mudam nada. Mercado e Alojamento contam. O Espelho não forma Pátio: ele copia a Melhoria da esquerda, e ali o Pátio pede uma construção.
- **Conta**: Fileira e Praça entram na soma, junto da Forja e da Muralha. A Grande obra não as aumenta.
- **Guarnição**: os níveis a mais dão só tropas e atributos, sem Aprimoramento, Especialização, Doutrina nem Ápice, e não mudam o preço do próximo nível. A Ficha mostra os dois números: o Nível pago e o nível em que a construção luta. O Mercado rende como se tivesse esses níveis. O Alojamento continua parando no 3.
- **Pátio**: a Melhoria repete o efeito em toda a Área de influência, não só nas 4 do desenho. No Celeiro e na Moenda dobra o bônus, não o que elas acumulam.
- **Mudanças**: o Tabuleiro é relido a cada jogada, movimento, Demolição ou expansão, e a Planta se forma ou se desfaz na hora. Demolir uma construção do desenho tira o bônus já na Batalha seguinte. Antes de confirmar, o Lote mostra o que vai se formar ou se desfazer.
- **No Tabuleiro**: o contorno aparece ao formar e ao passar o mouse ou tocar; no resto do tempo, só uma marca de cor no canto do Lote.

| Carta | Raridade e preço | Efeito |
|---|---|---|
| Traçado régio (Dádiva) | Incomum, 35 | Uma Planta formada, à escolha, sobe 1 nível até o fim da run: +20 pontos na Fileira ou na Praça, +1 nível na Guarnição, ou a Melhoria do Pátio conta mais uma vez |

- A escolha usa a tela da Cópia régia, com uma opção por tipo de Planta formado e o bônus de antes e de depois. Nada é pago antes da escolha.
- O nível é do tipo de Planta e não se perde quando o desenho se desfaz. Não tem teto. A carta não aparece sem Planta formada; guardada na Reserva sem nenhuma, fica apagada com o motivo.
- **Selos**: a Melhoria Gêmea no Pátio conta quatro vezes, porque as duas contagens se multiplicam, e seis com o Pátio no nível 1. A Arena Gêmea no Pátio soma cada abate uma vez só. O Traçado régio Gêmeo sobe 2 níveis da Planta escolhida.

### Terrenos

- Cada expansão do Tabuleiro, comprada ou grátis, traz 2 Lotes com Terreno, de tipos diferentes entre si. São 8 no 5×5. O 3×3 inicial não tem nenhum.
- Os Terrenos são sorteados no começo da run. Os da próxima expansão aparecem apagados, fora da borda do Tabuleiro.

| Terreno | Efeito na construção que está nele |
|---|---|
| Bosque | Arqueiros e Torres com +20% de alcance |
| Veio de ouro | Os abates dela pagam +50% de ouro; o Mercado rende +50% |
| Pasto | +1 tropa no Esquadrão |

- **Conta**: o Bosque entra na soma, junto do Farol. O Pasto soma como o Alojamento, antes do que dobra o Esquadrão, dentro do teto de tropas vivas. O Veio vale sobre tudo o que o abate paga, já com os bônus; com a Onda Miserável, não paga nada. A fração de ouro que sobra fica guardada no Lote e entra nos abates seguintes, até o fim da run. No Mercado, o +50% vale sobre a renda já com o nível de luta e o Aprimoramento, arredondada para o inteiro mais próximo.
- **O que não combina**: uma Melhoria ou uma construção que não aproveita o Terreno ocupa o Lote normalmente e não ganha nada.
- **O Terreno nunca some**: mover ou demolir só o libera, e a construção seguinte o aproveita. Um Lote vazio com Terreno conta como vazio para a Clareira.
- **Plantas**: o Terreno não entra no desenho, e os dois bônus se somam.
- No Tabuleiro, árvores, pedras de ouro ou ovelhas ficam no canto do Lote. A Ficha mostra o efeito, também com o Lote vazio.
- **Selos**: "Expandir território" Gêmea revela os Terrenos das duas expansões, e os quatro aparecem apagados enquanto ela está selecionada. Na construção Gêmea, o Pasto soma antes de o Esquadrão dobrar, e o Mercado Gêmeo no Veio rende o dobro com o +50%. O Veio não muda o ouro da Dourada nem a cobrança da Arrendada.

### Demolição

- No Planejamento, o painel do Lote tem "Demolir", ao lado de "Mover" e "Subir nível". Vale para qualquer Lote ocupado: construção, Melhoria, construção inicial e Lendária, menos a construção com o Selo Fincada, em que o botão aparece apagado com o motivo.
- O botão mostra o ouro que volta e pede um segundo clique. A construção com Aprimoramento, Especialização ou Doutrina pendente só pode ser demolida depois da escolha. Demolir a última construção é permitido.
- Demolir libera o Lote e devolve 50% do ouro pago de fato nele: carta, com o preço do Selo, níveis e Lendária. Não contam o que veio de graça, o custo de Mover e a cobrança da Arrendada. A construção inicial devolve só metade dos níveis pagos. A Efêmera demolida antes do prazo também devolve metade.
- Vai junto tudo o que é do conteúdo do Lote: nível, escolhas, Selo e o acumulado da Arena. O Terreno e a marca dos Alicerces ficam no Lote.
- A Melhoria e a Lendária sobre Melhoria têm um painel próprio, só com "Demolir".
- A Lendária demolida não volta: cada uma sai uma vez por run. Se o Ingrediente de uma Fusão é demolido com a Lendária na Mão, ela fica apagada até ele voltar.
- As cartas que reagem à Demolição só contam o que já passou por uma Batalha no Tabuleiro. Demolir o que foi jogado no mesmo dia só devolve o ouro.
- A carta Efêmera que some conta como Demolição para as cartas que reagem a ela, sem devolver ouro.
- Nada tira uma construção Fincada do Lote, nem a Pira nem um Pacto.

### Obras do Castelo

Melhorias permanentes na run, compradas direto com ouro desde a rodada 1. No Planejamento, sem carta selecionada, clicar no Castelo abre o painel com efeito, preço e quantidade comprada. A Obra de compra única aparece como "Concluída" depois de comprada. Clique direito, Esc ou um clique fora fecham. As Obras são zeradas na run nova.

| Obra | Efeito | Preço |
|---|---|---|
| Muralhas reforçadas | +25% da vida máxima com que o castelo começou a run (já com Brasão e Relíquias) e cura do mesmo valor | 80, ×1,4 a cada compra (80, 110, 155, 220...) |
| Torreão | O castelo atira como uma Torre de nível 1; cada compra seguinte vale um nível de Torre | 120, ×1,4 a cada compra (120, 170, 235, 330...) |
| Segunda Reserva | A Reserva passa a ter 2 espaços | 150, uma vez |
| Corte ampliada | +1 carta por Mão, a partir da próxima distribuição ou troca; soma com o Cálice Dourado | 250, uma vez |

Os preços que crescem são compostos e arredondados para múltiplos de 5.

**Obras de segundo grau**: quatro Obras que só abrem no Reinado, cada uma para quem já comprou ao menos uma vez a Obra correspondente, que continua à venda. Nenhuma tem limite de compras.

| Obra | Abre com | Efeito por compra | Preço |
|---|---|---|---|
| Ameias | Muralhas reforçadas | Vida das tropas ×1,1 | 400, ×1,4 a cada compra |
| Armaria | Torreão | Dano das tropas, das Torres e do Torreão ×1,1 | 400, ×1,4 a cada compra |
| Casa dos selos | Segunda Reserva | Uma carta da Reserva ganha o Selo Dourada, Gêmea ou Fincada, à escolha | 500, ×1,4 a cada compra |
| Chancelaria | Corte ampliada | 1 Decreto entre 3, na hora; uma vez por dia | 600, ×1,5 a cada compra |

- No painel, cada uma fica ao lado da que a abre. Antes da Vitória aparece apagada, com "Abre no Reinado"; depois, sem a Obra que a abre, com "Abre com" e o nome dela.
- **Ameias e Armaria**: entram na camada dos multiplicadores, junto do Arsenal, sem teto (ver [ADR 0002](adr/0002-multiplicadores-sem-teto.md)). Não valem para os convertidos, como as Melhorias.
- **Casa dos selos**: a tela mostra cada par de carta e Selo, com a regra e o preço novo da carta. Só oferece os Selos que cabem na carta, e o novo substitui o que ela tem. O ouro só sai na escolha; cancelar não cobra. Sem carta que aceite Selo, o botão fica apagado com o motivo.
- **Chancelaria**: os Decretos são os do sorteio normal, sem os de Facção. Na Provação Sem lei não pode ser comprada, e o painel diz o motivo.
- "A próxima Obra custa o dobro", do Mestre de obras, vale também para estas.
- O Torreão usa o alcance e a cadência da Torre, medidos do centro do castelo, e a mesma prioridade de alvos. Só atira depois do Grito e não recebe Melhorias, só a Armaria. A Blindada reduz o dano dele como o de uma Torre.
- Os abates do Torreão são do Castelo. Golpe de misericórdia encadeia a partir deles; efeitos por construção, como Sede de sangue e Troféus, não valem.

## 4. Construções e níveis

| Construção | Efeito |
|---|---|
| Quartel | Esquadrão de guerreiros |
| Lançaria | Esquadrão de lanceiros |
| Arquearia | Esquadrão de arqueiros |
| Monastério | Esquadrão de monges |
| Torre | Atira do Lote durante a Batalha |
| Mercado | Aumenta a renda fixa |
| Alojamento | +1 tropa nos Esquadrões das construções vizinhas (Cruz) |

- Jogar a carta de uma construção em cima da mesma construção sobe o Nível, até o 3. Cada um desses níveis dá mais tropas e atributos.
- Do nível 4 em diante, o nível é pago com ouro no painel da construção, sem carta: 100 para o nível 4 e ×1,35 a cada nível seguinte (100, 135, 180, 245, 330...), por construção. O nível só para no 255, onde o painel mostra "Já está no nível máximo".
  - Cada nível pago multiplica por 1,25 a vida e o dano das tropas ou o dano da Torre. No Monastério, também a cura dos monges, incluindo a Cura em área e o Relicário. No Mercado, soma a mesma renda dos níveis anteriores.
  - O número de tropas para de crescer no nível 3, e o Alojamento não passa dele.
  - Uma construção com Aprimoramento, Especialização ou Doutrina pendente não sobe até a escolha ser feita. Uma construção Lendária sobe e mantém o efeito.
- **Nível pago e nível de luta**: o nível pago é o que o jogador comprou, e dele dependem o preço, o Aprimoramento, a Especialização, a Doutrina e o Ápice. O nível de luta decide tropas, atributos e a renda do Mercado. Os dois são iguais, menos na construção do meio de uma Guarnição, que luta 2 níveis acima.
- No nível 2, o jogador escolhe 1 entre 2 Aprimoramentos, sorteados de um conjunto de 3 da construção. São bônus pequenos de atributo, sem mudar o comportamento. Todas as construções têm Aprimoramento.
- No nível 3, o jogador escolhe 1 entre 3 Especializações que mudam o comportamento da construção. A terceira opção de cada uma é uma ponte com outra mecânica do jogo. Mercado e Alojamento não têm Especialização.
- As escolhas usam a mesma tela, e o Planejamento só continua depois da escolha.

| Construção | Aprimoramentos (nível 2) | Especializações (nível 3) |
|---|---|---|
| Quartel | +1 tropa · +20% vida · +Peso | Escudeiros · Berserkers · Guarda real (Peso muito maior) |
| Lançaria | +1 tropa · +20% dano · +15% alcance | Lanças longas · Investida · Caçadores (perseguem Corredores, dano dobrado neles) |
| Arquearia | +1 tropa · +20% cadência · +20% alcance | Flechas de fogo · Flechas perfurantes · Flechas de caça (abates dão ouro extra) |
| Monastério | +1 monge · +25% cura · +20% alcance | Cura em área · Bênção · Relicário (morte de monge vale Mártires em dobro; sem o Decreto, cura pouco em volta) |
| Torre | +20% dano · +20% cadência · +20% alcance | Torre incendiária · Torre rápida · Torre de vigia (dano dobrado em Sitiantes) |
| Mercado | +renda · +2 no teto de Juros · +1 ouro por abate | — |
| Alojamento | +1 tropa a mais · área em Anel no lugar da Cruz · vizinhos +10% vida | — |

### Doutrina e Ápice

- As construções com Especialização têm dois níveis-marco pagos com ouro. Mercado e Alojamento ficam de fora.
- **Nível 5, Doutrina**: o jogador escolhe 1 entre as 2 Doutrinas da Especialização daquela construção.
- **Nível 8, Ápice**: a construção ganha o remate da Doutrina escolhida, sem escolha. O Ápice só amplifica a Doutrina; não traz comportamento novo. Um aviso sobe da construção e a fita dela no Tabuleiro fica vermelha.
- Os níveis 5 e 8 custam o preço normal do nível e dão também o ×1,25 de sempre.
- A Doutrina usa a mesma tela da Especialização e é a última da fila de escolhas do Planejamento. A construção com Doutrina pendente não sobe de nível até a escolha.
- A tela de Especialização mostra, embaixo de cada opção, as duas Doutrinas dela. O painel da construção desenha a árvore inteira, com o caminho percorrido aceso, o nível de cada marco e a próxima escolha.
- A construção Lendária também escolhe Doutrina e soma tudo.
- A Ficha mostra a Doutrina e o Ápice junto do Aprimoramento e da Especialização.
- **Em chamas**: marca de alguns segundos que o dano de fogo (Flechas de fogo, Torre incendiária, o Poder Incêndio e a Chuva de flechas com 10 cópias) deixa no inimigo, com um tom próprio. Não causa dano sozinha, e por isso não muda as cartas antigas; as Doutrinas de fogo leem a marca. O Chefe também fica em chamas.

| Construção | Especialização | Doutrina | Efeito | Ápice |
|---|---|---|---|---|
| Arquearia | Flechas de fogo | Brasa | O inimigo que morre em chamas causa o dano de fogo da flecha em 1 inimigo próximo, que fica em chamas | Em 3 |
| | | Fornalha | Inimigos em chamas recebem +25% de dano de todas as fontes | +50% |
| | Flechas perfurantes | Ricochete | Depois do último alvo, a flecha volta para o inimigo mais próximo | Ricocheteia 3 vezes |
| | | Ponta pesada | Cada inimigo atravessado aumenta em 20% o dano da flecha no seguinte | 40% |
| | Flechas de caça | Cabeça a prêmio | O primeiro abate de cada arqueiro na Batalha rende ouro em triplo | Os 3 primeiros |
| | | Abate limpo | O inimigo atingido com menos de 15% de vida morre na hora | 30% |
| Quartel | Escudeiros | Parede | O guerreiro com outro guerreiro ao lado bloqueia o dobro | O triplo |
| | | Contragolpe | Cada bloqueio devolve ao atacante o dano bloqueado | Devolve o dobro |
| | Berserkers | Sede | Os guerreiros recuperam 10% do dano que causam | 25% |
| | | Último fôlego | Ao chegar a zero de vida, o guerreiro luta mais 3 s antes de cair | 6 s |
| | Guarda real | Provocação | Inimigos a até 2 tiles preferem atacar a Guarda | 4 tiles |
| | | Juramento | Com um guarda vivo, a Retaguarda recebe 20% menos dano | 40% |
| Lançaria | Lanças longas | Falange | +15% de dano por lanceiro ao lado, até 2 | +30% |
| | | Estocada | O golpe em linha empurra os inimigos atingidos para trás | Empurra o dobro |
| | Investida | Nova carga | Cada abate recarrega a Investida | O golpe da carga causa dano quíntuplo |
| | | Impacto | O golpe da carga atordoa por 1,5 s quem for atingido | 3 s |
| | Caçadores | Emboscada | O dano dobrado vale também em Sitiantes | Triplo nos dois |
| | | Rastro | Cada Corredor abatido dá +5% de dano aos Caçadores até o fim da Batalha | +10% |
| Monastério | Cura em área | Purificação | A cura em área fere os inimigos dentro dela pelo valor curado | Pelo dobro |
| | | Vigília | A tropa curada ganha +10% de cadência por 3 s | +25% |
| | Bênção | Fervor | A Bênção aumenta também a cadência | O dobro do bônus |
| | | Unção | A Bênção alcança o dobro da distância | Alcança todas as tropas |
| | Relicário | Relíquia caída | O monge morto deixa no chão uma relíquia que cura em volta por 5 s | 10 s |
| | | Entrega | Abaixo de 25% de vida, o monge morre e cura por inteiro o aliado mais ferido | Os 2 mais feridos |
| Torre | Torre incendiária | Chão em chamas | O chão atingido queima por 3 s: fere e deixa em chamas quem passa | 6 s |
| | | Estopim | O inimigo que morre em chamas explode em área | Explosão com o dobro do raio |
| | Torre rápida | Saraivada | A cada 10 disparos, o seguinte atinge 3 alvos | A cada 5 |
| | | Aquecimento | Cada disparo seguido no mesmo alvo causa +5% de dano, até trocar de alvo | +10% |
| | Torre de vigia | Alarme | Corredores e Sitiantes no alcance recebem +25% de dano de todas as fontes | +50% |
| | | Sentinela | +50% de alcance, e o dano dobrado vale também em Corredores | +100% de alcance |

- **Brasa**: vale para qualquer morte em chamas, também a causada por outra construção, por um Poder ou por outra brasa. Cada Arquearia com Brasa solta a sua, com o fogo da flecha dela, e o abate é dela. A morte por Exaustão não solta brasa.
- **Fornalha**: vale enquanto a Arquearia estiver no Tabuleiro, para quem queima por qualquer fogo. Duas Fornalhas somam os bônus.
- **Ricochete**: sai do último inimigo atravessado, procura o mais próximo dele a até 4 tiles e causa o mesmo dano da flecha que atravessa.
- **Ponta pesada**: o aumento é composto e conta o alvo como o primeiro atravessado.
- **Cabeça a prêmio**: triplica todo o ouro do abate, incluindo o das Flechas de caça. Um Reforço, que não rende ouro, não gasta o prêmio.
- **Abate limpo**: a conta é depois do dano do golpe, e ignora o Escudo. O Chefe é imune.
- As brasas e os ricochetes entram na mesma fila de reações da Morte explosiva e respeitam o teto dela por quadro.
- **Parede**: vale para guerreiros do mesmo lado, de qualquer Quartel. O bloqueio aumentado nunca passa de 90%.
- **Contragolpe**: o dano devolvido ignora o bloqueio do atacante e o abate é do Quartel.
- **Sede**: conta como cura. Gera Escudo com a Égide, vale metade na Onda Profana e para na Exaustão.
- **Último fôlego**: o guerreiro continua batendo e não pode ser curado; cai ao fim do tempo, com os efeitos normais de morte. Só acontece uma vez por vida; quem volta pela Cura divina não ganha outro.
- **Provocação**: vale também para os Sitiantes. O Chefe e os Corredores mantêm o alvo deles.
- **Juramento**: vale para arqueiros e monges enquanto houver um guarda daquele Quartel de pé. Dois Quartéis com Juramento multiplicam as reduções.
- **Falange**: conta lanceiros do mesmo lado, de qualquer Lançaria.
- **Estocada**: empurra para o leste, meio tile por golpe (1 tile no Ápice), sem tirar ninguém do campo. Depois do empurrão, o inimigo fica 1 s sem poder ser empurrado de novo.
- **Impacto**: o inimigo atordoado não anda, não ataca e não cura, e tem estrelas em volta da cabeça. Um novo atordoamento renova o tempo, sem somar.
- O Chefe é imune a atordoamento e a empurrão; a escolta e os Reforços não são.
- **Emboscada**: vale para Corredores e Sitiantes, com o mesmo multiplicador.
- **Rastro**: conta todo Corredor que cai na Batalha, seja quem for o autor. O bônus zera na Batalha seguinte.
- **Purificação**: fere pelo valor da cura em área, já com o nível do Monastério e com o corte da Onda Profana. Escudo e bloqueio do inimigo valem.
- **Vigília**: vale para quem recebe a cura direta e a em área.
- **Relíquia caída**: cura toda tropa a até 2 tiles, 6 de vida por segundo vezes a cura do nível do Monastério.
- **Entrega**: só acontece se houver aliado ferido e se a cura estiver valendo. Conta como morte de monge.
- As curas das Doutrinas seguem as regras de cura: geram Escudo com a Égide, valem metade na Onda Profana e param na Exaustão.
- **Chão em chamas**: queima num raio de 1 tile e fere a cada meio segundo por 15% do dano do disparo. Um disparo novo da mesma Torre no mesmo lugar renova o fogo em vez de somar.
- **Estopim**: a explosão causa o dano de um disparo da Torre num raio de 1,25 tile. Ela não põe fogo em ninguém; só explode de novo quem já estava em chamas. Vale para qualquer morte em chamas, e cada Torre com Estopim solta a sua.
- **Aquecimento**: o acúmulo zera ao trocar de alvo e no fim da Batalha. A Ficha o mostra durante a luta.
- **Alarme e Fornalha** no mesmo inimigo multiplicam: (1 + soma das Fornalhas) × (1 + soma dos Alarmes no alcance).
- A Blindada reduz também o dano do Chão em chamas e do Estopim. O Torreão não tem Doutrina.

## 5. Unidades

| Unidade | Papel |
|---|---|
| Guerreiro | Linha de frente; muita vida |
| Lanceiro | Dano alto; golpe em linha |
| Arqueiro | Longo alcance; flecha teleguiada |
| Monge | Cura o aliado ferido mais próximo; com a Égide, na falta de feridos, cura o aliado de vida cheia mais próximo |

- As tropas não persistem: quem morre volta na próxima Batalha. O investimento permanente é o Tabuleiro.
- **Atributos**: vida, dano, alcance, cadência e velocidade.
- **IA na Batalha**: avançar para o leste e atacar o inimigo mais próximo dentro do raio de detecção. Arqueiros e monges ficam atrás da linha de frente.
- **Escudo**: vida extra temporária de uma tropa.
  - Nasce da cura que sobra numa tropa de vida cheia quando o Decreto Égide está ativo, até metade da vida máxima por Égide.
  - Absorve dano antes da vida, depois das reduções (Guarda real, Muralha de escudos, bloqueio dos Escudeiros). Vale para golpes, para a explosão da flecha da Caçadora e para a da Onda Vingativa.
  - Some no fim da Batalha. A tropa que volta pelo Cemitério ou pela Legião volta sem Escudo.
  - A Fortaleza de ferro devolve dano também do golpe que o Escudo absorveu.
  - Conta como cura: a cura do monge (inclusive a Cura em área), a regeneração do Altar, o pulso da Catedral, a cura dos Mártires e do Relicário e o Poder Cura divina. Com a Égide, essas curas alcançam também tropas de vida cheia, com os feridos na frente.
  - O bloqueio dos Escudeiros é redução de dano, não cura: não gera Escudo e a Onda Profana não o corta.
  - A barra de vida aparece em tropas feridas ou com Escudo, com o Escudo num trecho claro na ponta.
- **Limites dos assets**:
  - não há animação de morte nem de dano recebido;
  - o monge não tem animação de ataque;
  - efeitos novos (explosões, ressurreições) usam o `Particle FX` do pacote e tingimento das sprites.

### Teto de tropas vivas

- No máximo **250 tropas** lutam ao mesmo tempo, igual ao limite dos inimigos.
- **O que não cabe vira Força extra**: se o Tabuleiro geraria 500 tropas, entram 250 com o dobro de vida, de dano e de cura. Nenhuma tropa comprada se perde.
- **Corte**: todos os Esquadrões na mesma proporção, com pelo menos 1 tropa cada um. A Força extra de cada Esquadrão compensa o que ele perdeu. A ordem dos Lotes não importa.
- **Conta**: a Força extra multiplica depois de todas as outras camadas, inclusive a regeneração. Não mexe nos valores fixos de efeitos em área (fogo, Catedral e Mártires).
- **Quem volta à vida** ocupa o lugar que deixou, então sempre cabe, e mantém a Força extra.
- **Desempenho**: o teto existe para a Batalha não travar. Se a demo `horde`, com 250 tropas, 50 convertidos e 250 inimigos, ficar abaixo de 50 quadros por segundo numa máquina com placa de vídeo, o teto desce, e a Força extra mantém o poder.
- Efeitos contados por tropa, como Pacto de sangue e Morte explosiva, contam as que estão em campo.
- **Na tela**: só acima do teto, perto do "Batalhar": "Tropas 500 de 250 · Força extra +100%". A Ficha mostra o mesmo por Esquadrão, com o total de vida, dano e cura.

## 6. Cartas

| Tipo | Como joga | Efeito |
|---|---|---|
| Construção | Num Lote vazio, ou em cima da mesma construção para subir o nível | Gera Esquadrão ou efeito próprio |
| Melhoria | Num Lote vazio | Afeta as construções na sua Área de influência |
| Decreto | Direto | Regra global e permanente |
| Poder | Ocupa um dos 4 espaços de Poder | Habilidade usada na Batalha, com usos por rodada; repetir a carta dá mais usos e, depois, força |
| Dádiva | Direto | Efeito único imediato |

**Áreas de influência**

| Formato | Lotes afetados |
|---|---|
| Cruz | Os 4 adjacentes |
| Diagonais | Os 4 cantos |
| Linha | A linha horizontal inteira |
| Coluna | A coluna vertical inteira |
| Anel | Os 8 ao redor |
| Acima | O Lote de cima; nada na linha do topo |

- Ao posicionar uma carta, o Tabuleiro destaca a área.
- Efeitos iguais se somam.

**Ordem da conta**
- Os atributos de uma construção são calculados em duas camadas. Primeiro a soma: todos os bônus do mesmo atributo se somam (Melhorias, Aprimoramento, Alojamento, Casa, Fileira, Praça e Bosque). Depois os multiplicadores, que multiplicam o resultado da soma e multiplicam entre si. Um Quartel com Forja e dois Arsenais bate `dano × (1 + 0,25) × 1,5 × 1,5`.
- Multiplicadores não têm teto de valor (ver [ADR 0002](adr/0002-multiplicadores-sem-teto.md)); o que segura essas cartas é o preço e a Raridade Rara.
- **Arsenal** é o multiplicador de dano: vale para as tropas e para a Torre na Cruz.
- **Grande obra** multiplica por 1,5 a parte da soma que vem de Melhorias, só nos bônus em porcentagem (Forja, Estandarte, Muralha, Oficina, Farol e Santuário). Não mexe em bônus de Aprimoramento, Alojamento, Casa, Planta ou Terreno, em valores que não são porcentagem (regeneração do Altar, retornos do Cemitério, ouro da Tesouraria, Troféus, Cofre-forte) nem em multiplicadores. Cópias do Decreto multiplicam entre si: duas valem ×2,25.
- Os fatores que já existiam fora dessa conta (nível, Grito de guerra, Fúria, Pacto de sangue, Mercenários, Santuário) continuam multiplicando o golpe depois dela.

**Cópia**
- O **Espelho** é uma Melhoria sem efeito nem formato próprios: repete a Melhoria do Lote imediatamente à esquerda, com o formato da copiada contado a partir do Lote do Espelho. Uma Forja com um Espelho à direita vale por duas Forjas, uma em cada Lote.
- Sem Melhoria à esquerda (borda do Tabuleiro, Lote vazio ou construção), o Espelho não faz nada: aparece apagado no Tabuleiro e a Ficha diz "sem Melhoria à esquerda para copiar".
- Espelho copia Espelho: a fila Forja, Espelho, Espelho aplica a Forja três vezes. A fila se quebra no primeiro Lote que não tem Melhoria.
- A cópia é inteira: vale para multiplicadores (um Espelho ao lado do Arsenal é outro ×1,5), para a Grande obra, que amplia a cópia como amplia a original, e para Melhoria Lendária (um Espelho ao lado da Legião dos Mártires dá os 3 retornos na própria área).
- O efeito é sempre o do Tabuleiro do momento: muda quando uma Melhoria é jogada ou transformada à esquerda e quando uma construção movida troca de Lote com a Melhoria copiada ou com o próprio Espelho.
- O Espelho não é Ingrediente de Fusão, não recebe a carta Lendária da Melhoria copiada e não conta como carta de Arquétipo dela.
- Ao posicionar o Espelho, o Tabuleiro destaca a área que a cópia teria naquele Lote; num Lote sem Melhoria à esquerda, nada é destacado.
- No Tabuleiro, o Espelho que copia mostra no canto o ícone da Melhoria copiada.

**Ficha**
- Aparece ao passar o mouse num Lote ocupado, com um pequeno atraso, no Planejamento e na Batalha. O clique abre o painel da construção, e a Ficha some enquanto ele está aberto.
- **Melhoria**: destaca a Área de influência, contorna as construções afetadas e mostra nome, formato, efeito e quantas construções afeta.
  - A do Espelho mostra o nome da copiada, o formato, o efeito e as construções afetadas a partir do Lote dele: "Espelho · Forja · Cruz · +25% de dano". Na Ficha da construção, a origem da cópia aparece como "Espelho".
- **Construção**: mostra nome, Nível, Aprimoramento, Especialização, Doutrina, Ápice e Lendária. Lista os efeitos recebidos somados por atributo, com a origem de cada um (Melhorias e Decretos que mudam o Esquadrão ou a construção), e destaca no Tabuleiro os Lotes de origem. Decretos de economia ficam de fora.
  - Os multiplicadores vêm depois dos bônus somados, em linhas próprias e com outra cor: "Multiplicador de dano ×2,25 Arsenal ×2" e, quando a construção recebe algum bônus em porcentagem de Melhoria, "Multiplicador das Melhorias ×1,5 Grande obra". A linha do bônus somado já mostra o valor com a Grande obra.
  - O total de Tropas é o que o Esquadrão ganha de fato ao sair: Alojamento, Aprimoramento, Recrutamento, Soldo e a Trombeta de Guerra, já dentro do teto de tropas vivas.
  - Os bônus do ouro guardado (Mercenários, Soldo e Cofre-forte) aparecem com o ouro do momento no Planejamento e com o ouro medido no começo durante a Batalha.
  - Com a Sede de sangue, mostra a cadência por abate e, durante a Batalha, a cadência acumulada pelos abates daquela construção; com os Troféus, mostra por quanto os abates contam.

### Selos

- Cada carta da Mão que não é Lendária tem uma chance de 8% de vir com um Selo, sorteado por igual entre os que cabem nela. No máximo um Selo por carta. A Rara garantida e a carta de Facção também podem ter.
- A construção ou Melhoria jogada com Selo o mantém para sempre, inclusive ao mudar de Lote. O Selo da carta guardada na Reserva não muda.

| Selo | Preço | Efeito | Sai em |
|---|---|---|---|
| Dourada | Normal | Rende 5 de ouro em cada Espólio | Construção, Melhoria, Decreto, Poder |
| Gêmea | +50% | O efeito vale duas vezes | Todos os tipos |
| Efêmera | Metade | Some depois de 3 Batalhas, sem devolver ouro | Construção, Melhoria, Decreto, Poder |
| Arrendada | Um terço | Cobra 5 de ouro em cada Espólio | Construção, Melhoria, Decreto, Poder |
| Fincada | Normal | Vale um nível a mais, mas a construção não pode mudar de Lote nem ser demolida | Construção |

- "Expandir território" só aceita Gêmea, e só se ainda couberem duas expansões.
- **Subir o nível com uma carta com Selo**: o Selo passa para a construção que não tem nenhum, e vale o preço do Selo. Quando ele não passa, a carta é jogada como normal: preço normal, e só sobe o nível. A Efêmera nunca passa para uma construção que já estava no Lote.
- **Gêmea**: a construção de tropa gera dois Esquadrões, a Torre solta duas flechas por disparo (em dois alvos, se houver), o Mercado rende em dobro e o Alojamento dá o dobro de tropas. A Melhoria vale por duas, o Decreto conta como duas cópias, o Poder conta o dobro de cópias e a Dádiva tem o efeito em dobro. Soma com a Cidadela (quatro Esquadrões), dentro do teto de tropas vivas.
- **Efêmera**: conta a Batalha do dia em que foi jogada e some no Espólio da terceira. Os níveis pagos vão junto. O painel e a Ficha mostram os dias que faltam. No Decreto, some uma cópia; o acumulado dele só fica se restar outra.
- **Arrendada**: a cobrança vem depois dos Juros e o ouro para em zero, sem dívida. Acaba quando a construção ou Melhoria sai do Tabuleiro ou quando o Poder é descartado; no Decreto, nunca acaba.
- **Fincada**: num Lote vazio, a construção entra no nível 2 e já abre o Aprimoramento. Em cima de uma de nível 1, vai ao nível 3 e abre as duas escolhas. O nível a mais não passa do 3. Também não troca de lugar com uma construção movida.
- **Fusão**: a construção ou Melhoria transformada em Lendária mantém o Selo, menos a Efêmera, que perde o Selo e fica permanente.
- **Gêmea num Poder**: cada cópia conta em dobro, também as compradas antes, quando o Selo chega a um Poder que já estava no espaço. O limite de 5 usos continua valendo.
- **Cópias**: o Espelho copia o efeito em dobro da Gêmea, mas não o ouro da Dourada, a cobrança nem o prazo. Um Espelho Gêmeo dobra o que copia. A Cópia régia dá uma cópia sem Selo.
- **Na carta**: o nome do Selo e a regra em uma linha. Ao mirar um Lote em que o Selo não passa, a carta mostra o preço normal e o motivo.
- **No Espólio**, o ouro das Douradas e a cobrança das Arrendadas aparecem em linhas próprias, e o relatório da Batalha lista as Efêmeras que se foram.

### Sorteio, Reserva e lista de cartas

**Sorteio da Mão**
- A raridade é sorteada por carta, com um contador de azar escondido que garante raras de tempos em tempos.
- Uma construção que já está no Tabuleiro e ainda pode subir de nível por carta pesa o dobro.
- Cada carta pode ter a marca de um Arquétipo: Morte, Abate, Cura ou Ouro. A marca não aparece para o jogador.
  - Morte: Pacto de sangue, Morte explosiva, Mártires, Cemitério, Espólio das ruínas, Alicerces, Pira, Pensão e Moenda.
  - Abate: Espólio de guerra, Tesouraria, Sede de sangue, Troféus, Golpe de misericórdia, Arena e Vira-casaca.
  - Cura: Monastério, Altar, Cura divina, Égide, Santuário e Retribuição.
  - Ouro: Mercado, Usura, Mercenários, Cofre-forte, Soldo e Banco real.
- O jogador tem um Arquétipo quando tem uma carta dele: construção ou Melhoria no Tabuleiro, Decreto ativo ou Poder num espaço.
- Cartas de um Arquétipo que o jogador tem pesam o dobro. Os dois pesos se multiplicam: um Monastério no Tabuleiro faz a carta Monastério pesar 4 vezes.
- O peso de Arquétipo vale também para o Decreto de prêmio do Espólio e para as 3 opções de Decreto depois da Onda de elite.
- O peso muda só a chance entre cartas da mesma raridade; a chance de cada raridade não muda.
- Cartas inúteis nunca aparecem. Exemplo: uma Melhoria de arqueiros sem nenhuma Arquearia. O Espelho só é sorteado com outra Melhoria, que não seja Espelho, no Tabuleiro; sem nenhuma, a carta guardada na Reserva fica apagada com "Nenhuma Melhoria para copiar". A Cópia régia só é sorteada com um Decreto ativo; sem nenhum, fica apagada com "Nenhum Decreto ativo". A Pira só é sorteada com um Lote que possa ser demolido. O Traçado régio só é sorteado com uma Planta formada.
- As raridades sorteadas são Comum, Incomum e Rara. A Lendária fica fora do sorteio e do contador de azar e só sai por Fusão (ver [ADR 0001](adr/0001-lendaria-so-por-fusao.md)).

**Reserva**
- Um espaço à esquerda da Mão guarda 1 carta. A Obra Segunda Reserva abre outro, com as mesmas regras. Toda run começa com um espaço vazio.
- Para guardar, o jogador seleciona uma carta da Mão e clica num espaço da Reserva, ou seleciona o espaço e clica na carta. Uma carta que não pode ser jogada agora também pode ser selecionada para guardar.
- Num espaço cheio, as duas cartas trocam de lugar: a antiga volta para o espaço da Mão.
- Trocar a Mão e começar a Batalha não mexem na Reserva.
- A carta da Reserva segue as mesmas regras de uma carta da Mão: mesmo preço, mesmos Lotes válidos e, se for o 5º Poder, a mesma tela de descarte. Clicar nela a seleciona; com ela selecionada, clicar num Lote válido a joga, e um segundo clique joga a carta que não pede Lote.
- Sem jogada válida, a carta continua na Reserva, apagada.
- Qualquer carta pode ser guardada, inclusive a Lendária.

**Revelação**
- A Mão entra com as cartas viradas, que desviram uma a uma.
- A Rara chega com brilho dourado.
- A Lendária desvira por último, com suspense: a carta treme, solta um feixe roxo e a câmera dá um pequeno tremor.
- A mesma linguagem vale para as telas de Aprimoramento e Especialização.

**Fusões e Lendárias**
- Uma Fusão é uma receita de Ingredientes que o jogador já tem. Pelo menos um Ingrediente fica no Tabuleiro.
- Ao completar os Ingredientes, a próxima Mão traz a Lendária garantida como uma 4ª carta. Ela continua na Mão se o jogador trocar a Mão. Se a Batalha começar sem ela ser jogada, passa a ter chance alta de voltar em cada Mão seguinte. Guardada em qualquer espaço da Reserva, ela não é oferecida de novo enquanto estiver lá.
- A Lendária é de um dos tipos existentes, custa mais que uma Rara e cabe no ouro típico da fase. Ao ser jogada sobre o Ingrediente do Tabuleiro, transforma esse Ingrediente: a construção mantém Nível e Especialização e soma o efeito Lendário. Com mais de um Ingrediente igual, o jogador escolhe o Lote entre os destacados. Decretos usados como Ingrediente continuam ativos.
- Uma construção como Ingrediente pede nível 3 ou mais e, se tiver Especialização, qualquer uma delas.
- Um Poder é Ingrediente enquanto ocupa um espaço de Poder. Depois da Fusão ele continua no espaço, com os mesmos usos. Se o Poder for descartado com a Lendária já na Mão, ela continua na Mão e pode ser jogada; nas Mãos seguintes ela só volta se o Poder voltar a um espaço.
- Uma Doutrina é Ingrediente quando alguma construção do Tabuleiro a escolheu, em qualquer nível a partir do 5. A Lendária transforma essa construção, que mantém Nível, Especialização, Doutrina e Ápice. A dica da Fusão aparece na opção da Doutrina, na tela de escolha.
- Cartas de Facção, cartas de Demolição e uma Planta formada podem ser Ingredientes. Selo, Terreno e Traçado régio, não. Se a Planta se desfizer com a Lendária na Mão, a carta fica apagada até ela voltar.
- Cada Lendária sai no máximo uma vez por run.
- Cada Lote aceita uma só transformação Lendária. O Ingrediente transformado continua contando pelo seu tipo original em outras Fusões.
- As receitas são secretas. Na primeira vez, quando falta só um Ingrediente, a carta dele aparece na Mão com um leve brilho roxo, sem texto. Depois de descoberta, a Fusão fica no Perfil e as cartas de Ingrediente passam a mostrar a dica. Vale também para a carta de Poder na Mão e para a carta de Facção, na Mão e no conjunto mostrado no Espólio.
- Quando só falta a Fileira, o contorno dela fica roxo na prévia, antes de confirmar a jogada.

| Lendária | Ingredientes | Efeito |
|---|---|---|
| Legião dos Mártires (Melhoria) | Cemitério + Morte explosiva | Tropas no Anel voltam até 3× por Batalha |
| Chuva eterna (Construção) | Arquearia nv 3 + Farol | Cada disparo vira uma rajada de 3 flechas |
| Fortaleza de ferro (Construção) | Quartel nv 3 + Muralha | Guerreiros devolvem parte do dano recebido |
| Catedral (Construção) | Monastério nv 3 + Altar | Pulso periódico que cura todas as tropas |
| Tesouro do Rei (Construção) | Mercado nv 3 + Tesouraria + Usura | Juros sem teto |
| Lanças do horizonte (Construção) | Lançaria nv 3 + Estandarte | O golpe em linha atravessa a Onda inteira na direção do golpe |
| Bastilha (Construção) | Torre nv 3 + Oficina | A Torre atira ao mesmo tempo em todos os inimigos ao alcance |
| Cidadela (Construção) | Alojamento nv 3 + Recrutamento | As construções na área geram o Esquadrão em dobro |
| Baluarte sagrado (Melhoria) | Santuário + Égide + Retribuição | O Escudo das tropas na Coluna não tem limite de tamanho |
| Tambores de guerra (Melhoria) | Estandarte + Grito de guerra | As tropas da Linha lutam a Batalha inteira sob o Grito de guerra |
| Inferno (Construção) | Arquearia com Fornalha + Incêndio | A marca de em chamas não apaga, e cada flecha a mais no mesmo inimigo aumenta em 10% o dano que ele recebe, sem teto |
| Olho da tormenta (Construção) | Torre com Aquecimento + Sede de sangue | O acúmulo do Aquecimento não se perde ao trocar de alvo |
| Renegados (Construção) | Quartel nv 3 + Vira-casaca | Todo inimigo morto pelos guerreiros deste Quartel volta lutando do seu lado |
| Torre do ermo (Construção) | Torre nv 3 + Clareira | Dano ×1,15 para cada Lote vazio do Tabuleiro inteiro |
| Engenho de ossos (Melhoria) | Moenda + Pacto de sangue | O dano que a Moenda acumula vale também para as tropas na Cruz |
| Forja das ruínas (Melhoria) | Forja + Espólio das ruínas | Cada Demolição dá +10% a um multiplicador próprio de dano das construções na Cruz, Torres também |
| Irmandade de armas (Construção) | Fileira formada + Vanguarda | As construções daquela Fileira lutam com o nível da maior delas |

- **Renegados**: o convertido segue as regras da Vira-casaca, com as mesmas 50 vagas, e o efeito continua mesmo sem o Decreto. Só o golpe direto de um guerreiro converte: explosão, fogo e Golpe de misericórdia não. O que o convertido mata não converte ninguém pelos Renegados, mas conta para o Esquadrão e pode ser a conversão da Vira-casaca. O mesmo inimigo nunca volta duas vezes.
- **Torre do ermo**: conta os Lotes sem nada, sem a borda, e muda na hora ao jogar, demolir ou expandir. É um multiplicador só da própria Torre, sem teto, ao lado do bônus somado da Clareira.
- **Engenho de ossos**: mantém o acumulado de antes da Fusão. O sacrifício no Grito segue igual, e o ganho vale para as tropas já naquela Batalha. Entra na camada somada, então a Grande obra e o Espelho valem para os dois.
- **Forja das ruínas**: os 10% se somam: dez Demolições dão ×2, e cem dão ×11. Contam as Demolições da run toda, inclusive as de antes da Fusão, menos a do que foi jogado no mesmo dia. Mantém o bônus da Forja, o único que a Grande obra amplia. Sem teto, como a Torre do ermo (ver [ADR 0002](adr/0002-multiplicadores-sem-teto.md)).
- **Irmandade de armas**: transforma uma construção da Fileira, à escolha. O nível emprestado dá só tropas e atributos, como na Guarnição, e vale enquanto a Fileira existir.

- **Lanças do horizonte**: o golpe continua saindo do alcance normal do lanceiro; o que muda é até onde ele fere. Com as Lanças longas, nenhum inimigo leva o mesmo golpe duas vezes.
- **Bastilha**: cada disparo solta uma flecha por inimigo ao alcance, com o dano, a cadência e a Especialização da Torre.
- **Cidadela**: o dobro vale depois do Alojamento, do Aprimoramento, do Recrutamento, do Soldo e da Trombeta de Guerra, e dentro do teto de tropas vivas. O Alojamento transformado continua somando as suas tropas.
- **Baluarte sagrado**: mantém o bônus de dano do Santuário. O limite do Escudo é tirado por tropa: vale para as tropas das construções na Coluna, e as outras seguem o limite da Égide.
- **Tambores de guerra**: mantêm o bônus de velocidade do Estandarte. O Grito de guerra começa no Grito e não acaba: vale também para a tropa que entra ou volta durante a luta. Os Tambores dão sempre os bônus de 1 cópia. Quando o Poder também está ativo, usado ou automático, nada soma: em cada bônus (dano, velocidade e cadência) vale o maior dos dois, e no fim dele a tropa volta ao dos Tambores. Um Espelho que copia os Tambores leva o efeito para a Linha dele.
- **Inferno**: só as flechas daquela Arquearia contam, e a primeira só marca. O aumento soma com o da Fornalha e multiplica com o do Alarme. Vale também no Chefe.
- **Olho da tormenta**: o acúmulo ainda zera no fim da Batalha.

**Catálogo inicial**

| Tipo | Cartas |
|---|---|
| Construções | Quartel, Lançaria, Arquearia, Monastério, Torre, Mercado, Alojamento, Expandir território |
| Melhorias | Forja (Cruz: +dano), Estandarte (Linha: +velocidade), Altar (Diagonais: regeneração), Muralha (Coluna: +vida), Cemitério (Anel: mortos voltam uma vez por Batalha), Oficina (Cruz: +cadência), Farol (Coluna: +alcance), Tesouraria (Anel: abates dão +ouro), Santuário (Coluna: tropas com Escudo causam +25% de dano), Troféus (Linha: abates das construções contam em dobro, para os efeitos de abate e para o ouro), Cofre-forte (Cruz: o ouro guardado conta em dobro em Mercenários e Soldo), Arsenal (Rara, Cruz: ×1,5 no dano, depois dos bônus somados), Espelho (Rara: repete a Melhoria do Lote à esquerda, a partir do próprio Lote), Arena (Rara, Cruz: a cada 10 abates das construções na área, +1% de dano para elas, para sempre) |
| Decretos | Pacto de sangue (cada morte aliada dá +dano até o fim da Batalha), Morte explosiva (aliados explodem ao morrer), Recrutamento (+1 tropa por Esquadrão), Espólio de guerra (ouro por abate em dobro), Fúria (tropas abaixo de 50% de vida batem mais), Mártires (a morte de um monge cura em área), Vanguarda (a primeira tropa de cada Esquadrão tem vida em dobro), Usura (teto de Juros maior), Égide (a cura que sobra vira Escudo, até metade da vida), Retribuição (o Escudo que quebra causa em área o dano que absorveu, dentro do teto de reações em cadeia por quadro), Sede de sangue (cada abate dá +4% de cadência ao Esquadrão ou à Torre que matou, até o fim da Batalha, com teto de +60% por Decreto), Golpe de misericórdia (o dano que sobra de um abate passa para o inimigo mais próximo do morto, a até 3 tiles, e pode encadear), Mercenários (+1% de dano das tropas a cada 10 de ouro guardado, até +50%), Soldo (+1 tropa por Esquadrão a cada 50 de ouro guardado, até +3), Grande obra (Rara: os bônus em porcentagem das Melhorias valem ×1,5), Crônica de guerra (Rara: +1% de dano das tropas, para sempre, a cada Onda eliminada sem Vazamento), Banco real (Rara: +1 de renda fixa, para sempre, a cada Espólio em que os Juros batem o teto), Espólio das ruínas (Rara: cada Demolição dá +3% de dano às tropas, para sempre), Alicerces (Incomum: a construção jogada num Lote que já teve uma Demolição entra um nível acima) |
| Poderes | Chuva de flechas, Grito de guerra, Cura divina, Incêndio, Explosão |
| Dádivas | Reparo do castelo, Baú de ouro, Cópia régia (Rara: dá uma cópia de um Decreto ativo, à escolha), Traçado régio (Incomum: sobe 1 nível de uma Planta formada, à escolha), Pira (Incomum: demole um Lote à escolha e devolve 100% do ouro gasto nele) |

**Poderes**

| Poder | Raridade | Efeito, com 1 cópia | Nunca menos que |
|---|---|---|---|
| Chuva de flechas | Comum | 3,3× o golpe de referência numa área | 40 |
| Grito de guerra | Comum | Tropas +30% de dano e velocidade por 10 s | — |
| Cura divina | Incomum | 50% da vida máxima de cada tropa numa área | 60 |
| Incêndio | Incomum | Fogo numa área por 5 s: 1,25× o golpe de referência por segundo | 15 por segundo |
| Explosão | Rara | 12,5× o golpe de referência numa área pequena | 150 |

Todos custam 40 de ouro. O Vendaval está nas cartas de Facção.

- **Golpe de referência**: o maior dano por golpe entre os Esquadrões e as Torres que lutam no dia, com nível de luta, bônus somados, multiplicadores e Força extra. O monge não conta. Uma construção apagada pelo Embargo também não, e a que luta pela metade conta pela metade.
  - É medido no Grito, depois do sacrifício da Moenda, e vale até o fim da Batalha, mesmo que o Esquadrão caia. Antes do Grito, o Poder usa o Tabuleiro daquele momento.
  - Ficam de fora os bônus que só as tropas recebem em campo: Fúria, Pacto de sangue, Santuário, Mercenários, Mesma lâmina, Crônica de guerra, Espólio das ruínas, Tempestade e o Grito de guerra.
- **Mínimo**: vale antes da força das cópias, também sem nenhuma construção que ataque. Com um Quartel de nível 1, que bate 12, cada Poder de dano causa o mínimo.
- **Peso do ouro** limita cada golpe do Poder. A Onda Profana corta a Cura divina pela metade; o Jejum e a Exaustão a param.
- **Na tela**: a carta traz o múltiplo; o painel, o dano ou a cura de agora, com a força das cópias. Números de 10 mil para cima aparecem abreviados: "12,3 mil", "1,2 mi".

**Cópias de Poder**

| Cópias | Usos por Batalha | Força |
|---|---|---|
| 1 a 5 | Um por cópia | ×1 |
| 6 | 5 | ×1,2 |
| 10 | 5 | ×2 |
| 20 | 5 | ×4 |

- Repetir um Poder soma uma cópia. As cinco primeiras dão um uso cada; da 6ª em diante, cada uma dá +20% de força, sem limite.
- **A força** multiplica o dano da Chuva de flechas, do Incêndio e da Explosão, a cura da Cura divina, o bônus de dano do Grito de guerra e o dano que o Vendaval causa a partir da 5ª cópia. A velocidade do Grito fica em +30%.
- **Usos fora das cópias**: o Relicário, o Desertor e a Tempestade mexem nos usos depois do limite de 5. O uso do Relicário não conta como cópia, e a Gêmea não o dobra.
- **Descartar** o Poder perde todas as cópias, e com elas os marcos.
- **Na carta**: "Você tem 7" e o que a compra dá, já com o efeito da Gêmea. **No painel de Poderes**: as cópias e, a partir da 6ª, a força. A tela de descarte mostra o mesmo.

**Marcos dos Poderes**

Com 5, 10 e 20 cópias, o Poder ganha um efeito novo, que soma aos anteriores.

| Poder | 5 cópias | 10 cópias | 20 cópias |
|---|---|---|---|
| Chuva de flechas | Área 50% maior, também na mira | Deixa em chamas quem atinge | Uma segunda chuva igual cai 1 s depois, no mesmo lugar, sem gastar uso |
| Grito de guerra | Dura 15 s | Um sai sozinho no Grito que abre a Batalha, sem gastar uso | Também dá +30% de cadência, que não cresce com as cópias |
| Cura divina | A cura que sobra vira Escudo, mesmo sem a Égide | Cura todas as tropas do campo e não pede alvo | Traz de volta as tropas que caíram, com metade da vida |
| Incêndio | Dura 10 s | Quem morre nele o espalha por 3 s ao redor | Causa o dobro de dano no Chefe |
| Explosão | Atordoa por 1,5 s quem sobrevive, menos o Chefe | Raio dobrado, também na mira | Quem morre nela explode também |
| Vendaval | Fere quem ele leva, com o dano da Chuva de flechas de 1 cópia vezes a força das cópias do Vendaval | Atordoa por 2 s quem chega à entrada | Leva também o Chefe |

- **Gêmea** conta em dobro aqui também: o marco de 10 cópias chega com 5 compras.
- **Chamas da Chuva de flechas**: a marca "Em chamas" de sempre e, enquanto ela durar, o dano por segundo do Incêndio de 1 cópia, em dois golpes por segundo. A força das cópias da Chuva não aumenta esse dano. Chamas novas renovam o tempo e não somam dano. Fornalha, Brasa, Estopim e Inferno leem a marca como a do Incêndio, e as flechas do Poder não contam para o acúmulo do Inferno.
- **Golpes do Incêndio**: fere duas vezes por segundo, com o mesmo dano total, e deixa em chamas na hora quem está nele. O Peso do ouro limita cada golpe, já com o dobro do Chefe. Fogos de usos diferentes somam dano.
- **Fogo espalhado**: vale para qualquer inimigo que morra dentro do Incêndio, seja qual for o golpe. Tem metade do raio e o dano por segundo do Incêndio que o criou, também no Chefe. Não se espalha de novo. Vários fogos espalhados não somam dano no mesmo inimigo, mas somam com o do Incêndio. Quem morre onde já arde um fogo espalhado só renova o tempo dele. Entra na fila de reações, dentro do teto dela por quadro, e os abates dele contam para a Maior cadeia; como é dano de Poder, respeita o Peso do ouro.
- **Grito de guerra automático**: sai uma vez por Batalha, com a força e os marcos das cópias, mesmo sem usos restantes. O Embargo Silêncio o impede. Usar o Poder enquanto ele dura só recomeça o tempo. A cadência vale também para a cura dos Monges.
- **Segunda chuva**: repete a área, o dano e as chamas da primeira e acerta quem estiver no lugar na hora.
- **Escudo da Cura divina**: até metade da vida máxima da tropa, somado ao limite de cada Égide. Vale também para tropas de vida cheia. Na Onda Profana, essa metade cai para um quarto; a parte da Égide não muda.
- **Volta da Cura divina**: a tropa volta no lugar em que caiu, com os atributos que tinha e metade da vida.
  - Cada tropa volta no máximo uma vez por Batalha por este marco. Cemitério, Legião dos Mártires e Segunda vida são gastos antes, e a Cura traz a tropa depois que eles acabam.
  - O teto de tropas em campo vale aqui. Sem vaga para todos, voltam primeiro os que caíram antes; os outros esperam o próximo uso.
  - Só voltam tropas de Esquadrão mortas na luta. Os sacrificados pela Moenda e os Vira-casacas não voltam, nem o sacrificado que o Último fôlego segurou de pé. O sacrificado que o Cemitério trouxe de volta e depois caiu na luta pode voltar.
  - O que a tropa já gastou na Batalha continua gasto: os abates do Cabeça a prêmio, a espera da Investida e o Último fôlego. O bônus que os Caçadores juntaram com o Rastro também se mantém.
  - Com Jejum ou Exaustão, ninguém volta. Na Onda Profana, a cura vale metade, e a volta continua com metade da vida.
- **Cadeia da Explosão**: quem morre explode com metade do dano da Explosão, já com a força das cópias, no raio original de 1 tile. Quem morre nessas explosões também explode, com o mesmo dano, sem cortar pela metade de novo. Elas não atordoam. Entram na fila de reações da Morte explosiva e respeitam o teto dela por quadro, mas valem como dano de Poder: ignoram Escudo e Bloqueio, respeitam o Peso do ouro e contam para o Maior golpe.
- **Dano do Vendaval**: segue o golpe de referência e o mínimo da Chuva de flechas. Cada uso fere, mesmo com vários no mesmo instante. Quem morre cai onde estava, e o Peso do ouro limita cada golpe.
- **Chefe no Vendaval**: antes das 20 cópias, ele não é ferido nem levado. Com 20, é ferido e levado como os outros, mas continua imune ao atordoamento. A carta deixa de dizer "menos o Chefe" quando o jogador já tem ou alcança as 20 cópias com a compra.
- **Fim da Batalha**: a segunda chuva, os fogos e a cadeia da Explosão que ainda estiverem pendentes somem.
- **Na carta**: quando a compra alcança um marco, o texto dele aparece em destaque no lugar do que a compra dá. **No painel**: com o mouse em cima do Poder, os três marcos, com os alcançados acesos. Alcançar um tem a mesma festa do Ápice.

**Cartas exclusivas das Casas**

| Casa | Carta | Raridade e preço | Efeito |
|---|---|---|---|
| Ferro | Muralha viva (Decreto) | Rara, 60 | Guerreiros e lanceiros somam à própria vida 10% da vida máxima do castelo |
| Arco | Olho de águia (Decreto) | Rara, 60 | A flecha de arqueiro causa mais dano quanto mais longe o alvo, até +50% |
| Moeda | Mesada (Decreto) | Incomum, 35 | A primeira carta jogada em cada dia custa metade |
| Fé | Procissão (Decreto) | Incomum, 35 | No fim da Batalha, cada monge vivo cura 1% da vida do castelo |

- Cada uma abre na 3ª vitória com a Casa e só sai quando ela é a Casa da run. Entra no sorteio normal de Decretos, sem disputar o lugar da carta de Facção.
- Cópias somam. A segunda Mesada dá metade do preço também na segunda carta do dia.
- **Ordem do preço**: a tabela, a regra da Casa, o Selo, a Mesada e, por último, o aumento da Inflação.
- **Procissão**: a cura entra depois do Vazamento e não levanta um castelo caído. Conta também os monges convertidos pela Vira-casaca.

**Cópia régia**
- Jogar a carta abre a tela de escolha com os Decretos ativos, um de cada, com quantas cópias já valem. Escolher paga a carta e soma uma cópia, que vale na hora, como um Decreto jogado da Mão.
- Nada é pago antes da escolha: fechar a tela deixa a carta onde ela estava, na Mão ou na Reserva.
- Só é sorteada com pelo menos um Decreto ativo. Guardada na Reserva sem Decreto, fica apagada.

**Alicerces**
- Uma Demolição do que já lutou marca o Lote para sempre, mesmo sem o Decreto. A marca aparece com o Decreto ativo, no Planejamento, e a carta mirada diz em que nível a construção vai entrar.
- Cada cópia vale um nível, e soma com o Selo Fincada, até o nível 3. O nível a mais é grátis, e as escolhas dos níveis alcançados abrem na hora.
- Subir o nível de uma construção que já está no Lote e jogar Melhoria não mudam.

**Pira**
- É a única Dádiva que pede um Lote, e um Lote ocupado. O Lote sob o ponteiro mostra o ouro que volta.
- A Pira Gêmea demole dois Lotes, escolhidos antes de qualquer Demolição; cancelar no meio não gasta a carta. Se só restar um Lote possível, demole esse. Só vem Gêmea com dois Lotes que possam ser demolidos.

**Cartas que crescem**
- O Celeiro e a Moenda também crescem; as regras deles estão em "Cartas de Facção".
- Arena, Crônica de guerra, Banco real e Espólio das ruínas acumulam valor durante a run inteira. Nenhuma tem teto de valor (ver [ADR 0002](adr/0002-multiplicadores-sem-teto.md)), e o acumulado zera na run nova.
- O acumulado fica guardado na carta. O da Arena acompanha a carta quando uma construção movida troca de Lote com ela; o de um Decreto só se perde quando a última cópia some (Selo Efêmera).
- **Crônica de guerra**: cresce no fim da Batalha em que a Onda foi eliminada sem Vazamento, inclusive quando a Exaustão derruba os dois lados ao mesmo tempo. Com Vazamento, não cresce. Multiplica o dano das tropas junto dos outros Decretos; Torres não recebem.
- **Espólio das ruínas**: cresce a cada Demolição do que já passou por uma Batalha, inclusive a da Pira e a da Efêmera que some. Multiplica o dano das tropas junto dos outros Decretos; Torres não recebem.
- **Arena**: conta os abates das tropas e das Torres na Cruz, pela mesma regra de autoria do ouro e da Sede de sangue. Com Troféus, cada abate conta em dobro. Os abates da Batalha entram na Arena quando ela acaba, e o dano novo vale da Batalha seguinte em diante. O bônus é somado com o das outras Melhorias, e a Grande obra o amplia.
- **Arena e Espelho**: o Espelho dá o mesmo dano na própria Cruz, e os abates das construções dele também contam na Arena copiada.
- **Banco real**: cresce no Espólio em que os Juros pagos chegam ao teto da rodada, e a renda a mais entra a partir do Espólio seguinte. Com o Tesouro do Rei não há teto, então não cresce. Sem renda fixa (Relíquia Pacto do Avarento), a dele também não entra.
- Cópias do mesmo Decreto crescem juntas: cada gatilho soma uma vez por cópia ativa naquele momento. Uma cópia nova não multiplica o que já foi acumulado.
- A Ficha da Arena mostra os abates acumulados e o dano que ela dá; a lista de Decretos ativos mostra o acumulado da Crônica de guerra, do Banco real e do Espólio das ruínas.

**Ouro guardado na Batalha**
- O ouro guardado é medido uma vez, quando a Batalha começa, e nada é gasto. Ouro ganho durante a Batalha só conta na próxima.
- Mercenários e Soldo têm teto; cópias repetidas multiplicam o bônus e o teto.
- Com o Cofre-forte, o ouro guardado conta em dobro para as construções na Cruz (dois Cofres, em triplo); o teto não muda. Torres não recebem nada do ouro guardado.

### Cartas de Facção

- Vermelha, Amarela e Roxa têm cada uma um conjunto próprio de cartas, que nunca sai no sorteio normal da Mão. A Facção Preta não tem conjunto: elites, Chefes e revanches não dão carta de Facção.
- Eliminar uma Onda escolhida no Espólio pode trazer uma carta do conjunto daquela Facção na Mão do Planejamento seguinte. A Exaustão que derruba os dois lados conta; Vazamento não. O dia 1, de Onda fixa, não dá carta.
- A chance vem dos Traços da opção escolhida, sem contar os permanentes: 1 em 4 sem Traço, 1 em 2 com um e certeza com dois. Na Guerra do Embaixador, é sempre certeza.
- A carta tem a mesma chance de Selo das outras e substitui uma carta da Mão, sem dar carta a mais. Nunca ocupa o lugar da Lendária nem o da Rara garantida. Some se o jogador trocar a Mão e pode ser guardada na Reserva.
- O sorteio é entre as cartas úteis do conjunto, sem olhar a Raridade, com o peso dobrado de Arquétipo. O contador de azar não muda. A Raridade vale para o preço e o brilho. Sem carta útil, a Mão vem normal.
- Uma carta já oferecida só volta depois que todas as úteis do conjunto tiverem saído. Então o ciclo recomeça, também no Reinado. O registro zera na run nova.
- Vencer a Facção é o único caminho até a carta: o Decreto de prêmio do Espólio, as escolhas de Decreto depois da elite e do Chefe e o Decreto aleatório de um Pacto nunca trazem um Decreto de Facção. A Cópia régia pode copiar um que já esteja ativo.
- A carta do Espólio mostra o conjunto inteiro da Facção e a chance daquela opção. Uma carta fora da run, como os Decretos na Provação Sem lei, fica apagada com o motivo; se nenhuma do conjunto puder sair, a chance vira "nenhuma".

| Facção | Conjunto |
|---|---|
| Vermelha | Vira-casaca, Milícia, Décimo golpe |
| Amarela | Pensão, Clareira, Celeiro |
| Roxa | Moenda, Mesma lâmina, Segundo amanhecer, Vendaval |

**Decretos de Facção**

| Decreto | Facção | Raridade e preço | Efeito | Arquétipo |
|---|---|---|---|---|
| Vira-casaca | Vermelha | Rara, 60 | A cada 10 abates de um Esquadrão, o último inimigo volta lutando do seu lado até o fim da Batalha | Abate |
| Milícia | Vermelha | Incomum, 35 | Tropas de construções de nível 1 têm vida e dano em dobro | — |
| Décimo golpe | Vermelha | Incomum, 35 | O décimo ataque de cada Esquadrão causa 5× de dano | — |
| Pensão | Amarela | Comum, 35 | A cada 5 tropas mortas na Batalha, +1 de ouro no Espólio | Morte |
| Clareira | Amarela | Incomum, 35 | +8% de vida e dano para cada Lote vazio na Cruz da construção | — |
| Mesma lâmina | Roxa | Rara, 60 | Todas as tropas que atacam usam o dano do Esquadrão mais forte | — |

- **Cópias** se somam: Milícia ×3, Décimo golpe 10×, o dobro do ouro da Pensão e +16% da Clareira com duas. A Vira-casaca converte a cada 10 abates divididos pelas cópias, arredondando para cima. A Mesma lâmina não acumula: ativa, não é mais oferecida e não aparece na Cópia régia, e nunca vem com o Selo Gêmea.
- **Vira-casaca**: o convertido volta com metade da vida máxima e o mesmo dano, com a Força extra da Onda, mas sem Traços nem Papel. Luta como tropa comum até morrer ou a Batalha acabar.
  - A conversão vem depois do abate, que vale normal, com ouro e reações. O Chefe não é convertido; os Reforços podem ser.
  - O convertido é do Esquadrão que o converteu: os abates dele contam para esse Esquadrão, inclusive para a próxima conversão. A contagem zera a cada Batalha.
  - Conta como tropa no Pacto de sangue, na Morte explosiva e na Pensão, e tem 50 vagas próprias, fora das 250 do teto de tropas vivas. Com elas cheias, a conversão se perde. Não recebe Melhorias, não volta pelo Cemitério nem pela Legião e não entra na Mesma lâmina.
- **Milícia**: vale enquanto a construção está no nível 1; ao subir, perde o bônus. Só é oferecida com uma construção de tropa no nível 1. Não vale para a construção Fincada, que já entra acima do nível 1.
- **Décimo golpe**: a contagem é do Esquadrão inteiro e zera a cada Batalha. Cada golpe ou disparo conta um ataque, mesmo com vários alvos, e a rajada da Chuva eterna conta um só. Monges e Torres ficam de fora. Vale para a Façanha de maior golpe.
- **Pensão**: a tropa que volta e morre de novo conta outra vez; a que morre de Exaustão, não. O ouro entra no Espólio numa linha própria e a Onda Miserável não o corta.
- **Clareira**: só conta Lote do Tabuleiro sem nada; a borda não conta. Vale para as tropas e para o dano da Torre, na camada dos bônus somados. A Grande obra não a amplia.
- **Mesma lâmina**: o dano copiado é o da construção, com nível, bônus somados e multiplicadores. Os fatores de cada tropa, como Fúria, Pacto de sangue e Santuário, entram depois. Vale enquanto houver uma tropa viva do Esquadrão mais forte; quando ele cai, vale o próximo. Não tem teto (ver [ADR 0002](adr/0002-multiplicadores-sem-teto.md)).

**Outras cartas de Facção**

| Carta | Facção | Raridade e preço | Efeito | Arquétipo |
|---|---|---|---|---|
| Celeiro (Melhoria) | Amarela | Rara, 60 | A cada 3 Ondas eliminadas, +1 tropa para sempre no Esquadrão do Lote de cima | — |
| Moenda (Melhoria) | Roxa | Rara, 60 | No Grito, sacrifica 1 tropa de cada Esquadrão na Cruz; cada uma dá +2% de dano para sempre às Torres na Cruz | Morte |
| Segundo amanhecer (Dádiva) | Roxa | Rara, 60 | O calendário dos inimigos atrasa um dia | — |
| Vendaval (Poder) | Roxa | Incomum, 40 | Leva todos os inimigos de volta à entrada, menos o Chefe | — |

- **Celeiro**: tem um formato de Área de influência próprio, **Acima**, que é só o Lote de cima. Na linha do topo, não afeta nada até o Tabuleiro crescer. Conta as Ondas eliminadas sem Vazamento, como a Crônica de guerra.
  - O acumulado fica na carta, como na Arena: vale na hora para qualquer construção de tropa posta acima, acompanha a carta quando ela troca de Lote e se perde ao demolir o Celeiro. Não tem teto de valor.
  - As tropas somam junto do Alojamento, antes de a Cidadela dobrar, dentro do teto de tropas vivas. O Espelho dá o mesmo número ao Lote de cima dele.
  - No meio de um Pátio, com a Gêmea ou com os dois, as tropas dadas se multiplicam; as Ondas contadas, não.
  - Só é sorteado com uma construção de tropa e um Lote livre.
- **Moenda**: o sacrifício é uma morte aliada normal, que conta para Pacto de sangue, Morte explosiva, Mártires e Pensão, e a tropa pode voltar pelo Cemitério. Sai a última tropa da fila. O Esquadrão com uma só tropa não perde ninguém, e sem Torre na Cruz não há sacrifício.
  - O dano já vale naquela Batalha. O acumulado fica na carta, na camada dos bônus somados, e a Grande obra o amplia. O Espelho repete o dano, e os sacrifícios na Cruz dele também contam. O Torreão não recebe. O Pátio e a Gêmea multiplicam o dano dado, não as tropas sacrificadas.
  - Só é sorteada com uma Torre, uma construção de tropa e um Lote livre.
- **Segundo amanhecer**: o dia seguinte repete a posição de hoje no calendário, com o mesmo orçamento e a mesma vida dos inimigos. Elites, respiros, Audiências ainda não abertas, a Vidente e o Chefe vão um dia para a frente, e a Vitória passa a ser no dia 16. A Facção e os Traços continuam sendo escolhidos no Espólio; o teto de Juros, os prêmios e o recorde seguem o dia de verdade.
  - O atraso vale até o fim da run: no Reinado, os Chefes vêm nos dias 21, 26 e 31, as Audiências no 19 e no 24, e a força das Ondas fica sempre um dia atrás. A quantidade de Traços das opções também segue o calendário atrasado.
  - Vale uma vez por run, também no Reinado. Não pode ser jogado em dia de elite, de Chefe ou de revanche: nesses dias, e depois de usado, não é sorteado e fica apagado na Reserva. O Gêmeo atrasa dois dias.
  - Com a carta selecionada ou sob o mouse, a tela lista os próximos dias empurrados, como "Elite: do dia 10 para o 11" e "Chefe: do dia 15 para o 16".
- **Vendaval**: segue as cópias, os usos e os marcos dos outros Poderes. Leva também Corredores, Sitiantes, Reforços e quem já está no castelo. O Gêmeo conta 2 cópias. Os convertidos ficam onde estão. Só causa dano a partir da 5ª cópia e não conta como o empurrão da Estocada. A Exaustão continua correndo.

## 7. Ondas

- Cada inimigo vale pontos, e cada rodada tem um orçamento crescente: 9 pontos na rodada 1, 34% a mais por rodada até a 7 e +11 pontos por rodada dali em diante.
- As rodadas 5 e 10 são de elite, as rodadas 6 e 11 são de respiro, e a 14 é um alívio antes do chefe.
- No Reinado, a rodada seguinte à morte de um chefe é de respiro, o próximo chefe vem no primeiro múltiplo de 5 a pelo menos 3 rodadas da queda (caiu na 17, vem na 20; caiu na 18 ou 19, vem na 25), e não há elites.
- A vida dos inimigos cresce 8,5% da vida base por rodada. Da rodada 16 em diante, o orçamento cresce 8% por rodada, de forma composta, e a vida cresce cada vez mais rápido: 1,1 elevado a n × (1 + 0,13 × n), com n rodadas depois da 15 (×1,11 na 16, ×2,2 na 20, ×9 na 25, ×68 na 30). A Onda entra inteira de uma vez.
- Nenhuma Onda passa de 250 inimigos, contando o Chefe e as unidades extras do Brasão. O que o orçamento compraria além disso vira vida e dano para todos, Chefe inclusive: com o dobro do orçamento, são 250 inimigos com o dobro de vida e de dano. Ouro por abate e Vazamento crescem na mesma proporção, e a composição se mantém. A prévia e a carta do Espólio mostram a **Força extra**: "Força extra: +X% de vida e dano".

| Facção | Composição | Prêmio típico na escolha |
|---|---|---|
| Vermelha | Equilibrada | Ouro extra |
| Amarela | Muitos arqueiros | Ouro extra maior |
| Roxa | Lanceiros com monges | Carta rara garantida na próxima Mão |
| Preta | Elite e chefe | (fixa) |

- **Chefe** (rodada 15 e a cada 5 rodadas do Reinado): inimigo único da Facção Preta, gigante e com cor própria, com escolta grande e Papel de Sitiante, menos a Caçadora, que enfrenta as tropas. É sorteado 3 rodadas antes (12 no primeiro), nunca repete o anterior e não muda até cair. A prévia mostra o nome, a regra e o dia em que ele chega. Se o anterior caiu a menos de 4 rodadas do próximo, o anúncio sai já na rodada seguinte à queda.

| Chefe | Unidade | Aparência | Vida e dano | Regra |
|---|---|---|---|---|
| O Conquistador | Lanceiro | Vermelho, 1,6× | 18× e 2,2× | Com 50% da vida ou menos, fica furioso até o fim da Batalha: +50% de cadência e +30% de velocidade. Numa revanche já abaixo disso, começa furioso. |
| O Guardião | Guerreiro | Azul-claro, 1,9× | 14× e 2,2× | Recebe metade do dano de qualquer fonte, inclusive Poderes e explosões, com ao menos 1 inimigo da escolta vivo a até 3 tiles. Sem escolta por perto, dano cheio. |
| A Caçadora | Arqueiro | Verde, 1,8× | 110× e 10× | Mira arqueiros e monges, mesmo com outras tropas mais perto; sem Retaguarda, ataca as outras. Só vai ao castelo sem tropas de pé. A flecha causa o dano cheio também às tropas a até 1,25 tile do alvo. Escudo, bloqueio e reduções valem para todas elas. |
| O Profeta | Monge | Dourado, 1,8× | 100× e não ataca | Cura como um monge. A cada 10 s depois do Grito, chama 8 inimigos comuns da rodada, até 6 vezes por Batalha. |

Vida e dano multiplicam os da unidade comum, antes do crescimento por rodada.

- A Caçadora e o Profeta formam no centro da coluna dos arqueiros e na dos monges, atrás da escolta; os outros dois, à frente.
- **Reforços do Profeta**: entram pela entrada da Onda, sem elites nem Papel, com os Traços e a força extra da Onda. Contam no teto de 250 inimigos vivos: se não couberem todos, vem só o que cabe e a chamada é gasta. Não pagam ouro de nenhum tipo, contam como abate e no Vazamento, e param na Exaustão. A Batalha só é vencida quando o Profeta cai.

- Cada abate paga ouro proporcional aos pontos do inimigo.
- De quem é o abate: do Esquadrão da tropa que deu o golpe; da Torre que atirou; do Castelo, se foi o Torreão; de ninguém, se veio de um Poder; do Esquadrão da tropa que explodiu, na Morte explosiva. O abate de um Golpe de misericórdia fica com quem fez o primeiro abate. O relatório da Batalha, a Tesouraria, as Flechas de caça, a Sede de sangue e os Troféus usam a mesma autoria.

### Traços

Uma Onda pode ter até 5 Traços diferentes, 2 da opção do Espólio e 3 permanentes: regras extras que valem para todos os seus inimigos, menos o chefe, independentes da Facção e do Papel.

| Traço | Regra |
|---|---|
| Blindada | O inimigo recebe metade do dano de arqueiros e de Torres, inclusive o dano em área de Flechas de fogo, Flechas perfurantes e Torre incendiária. Poderes não são reduzidos. |
| Vingativa | O inimigo explode ao morrer e fere as tropas num raio pequeno, dentro do teto de reações em cadeia por quadro. |
| Regenerante | O inimigo recupera 1% da vida máxima por segundo. |
| Veloz | O inimigo anda e ataca 25% mais rápido. |
| Profana | A cura recebida pelas tropas vale metade enquanto houver inimigo da Onda vivo, e o Escudo gerado por ela também. |
| Miserável | Abates não pagam ouro, nem o ouro extra de Tesouraria, Flechas de caça, Espólio de guerra, Aprimoramento do Mercado e Troféus. |

- As elites das rodadas 5 e 10 não têm Traço: têm um Embargo (ver [Embargo e Arca](#embargo-e-arca)). O chefe nunca tem Traço. Nas outras rodadas os Traços vêm da opção escolhida no Espólio: nenhuma até a rodada 2, até 1 da rodada 3 à 8 e até 2 da 9 em diante.
- O Espólio nunca sorteia um Traço permanente. A opção sem Traço mostra "Só os permanentes" quando há algum, e o prêmio conta só os Traços da opção. Se o Traço escolhido como permanente já estiver na Onda seguinte, ele não se repete.
- A prévia da Onda e a carta do Espólio mostram o ícone, o nome e a regra de cada Traço da opção. Na prévia, os permanentes aparecem só como ícones; o nome e a regra ficam no topo da tela, ao passar o mouse.
- Os inimigos de uma Onda com Traço têm um tingimento próprio; com 2 Traços, as duas cores se misturam. Os permanentes não mudam o tingimento.

### Embargo e Arca

As elites das rodadas 5 e 10 e os Chefes do Reinado trazem um Embargo e, vencidos, dão uma Arca. O primeiro Chefe não tem nenhum dos dois.

**Embargo**: uma proibição que vale só na Batalha daquele dia.

| Embargo | Regra naquele dia | Só sai se houver |
|---|---|---|
| Flanco fechado | A coluna leste do Tabuleiro não luta: não gera Esquadrão nem atira | Construção de tropa ou Torre nela |
| Silêncio | Sem Poderes | Um Poder |
| Um de cada | De cada tipo de construção, só a de maior nível luta com força total; as outras têm metade da vida e do dano | Construções repetidas de um tipo que luta |
| Torres mudas | As Torres não atiram | Uma Torre |
| Jejum | Nenhuma cura funciona, e nenhum Escudo nasce dela | Uma fonte de cura |
| Portões fechados | Nenhuma carta pode ser jogada, nem da Reserva | Sempre |

- **Anúncio**: 2 dias antes da elite (dias 3 e 8) e, no Reinado, junto do anúncio do Chefe. Fica na prévia da Onda até o dia chegar.
- **Sorteio**: entre os que atingem o jogador no dia do anúncio. Se ele escapar depois, o Embargo não muda. Nenhum repete até todos os possíveis terem saído.
- Na elite, ocupa o lugar do Traço. No Chefe, soma aos Traços permanentes. Não vale na revanche. Nenhum Pacto o muda ou cancela.
- Se o calendário atrasa depois do anúncio, o mesmo Embargo vai junto para o dia novo; antes dele, o anúncio também atrasa.
- **Flanco fechado e Torres mudas**: o que não vai lutar aparece apagado no Tabuleiro, com o motivo na Ficha, e não ocupa vaga no teto de tropas. As Melhorias da coluna leste continuam valendo. Mover a construção a tempo a salva.
- **Um de cada**: no empate de nível, luta inteira a construção mais antiga. A metade se multiplica com a Força extra e vale também para quem volta à luta.
- **Jejum**: é fonte de cura tudo o que cura tropas durante a Batalha: monges, Altar, Cura divina, Mártires, a Catedral e as Especializações e Doutrinas que curam, inclusive a do Quartel que cura com o próprio dano. A recuperação do castelo no Espólio, da Casa da Fé, não conta e não é cortada. A Exaustão e o Profeta seguem como nos outros dias.
- **Portões fechados**: níveis, Obras, mover, demolir pelo painel, guardar na Reserva e trocar a Mão continuam livres.

**Arca**: níveis de graça para construções sorteadas.

- Vem com a eliminação da Onda de elite, pela mesma regra da escolha pós-elite, ou com a queda de um Chefe do Reinado, junto do Decreto.
- Dá +1 nível a 1, 3 ou 5 construções, com chances de 90%, 8% e 2%. Vale para qualquer construção que ainda possa subir, também acima do nível 3. Com menos construções que o sorteado, cada uma sobe uma vez só; sem nenhuma, a Arca se resolve sozinha.
- Abre no Planejamento seguinte, depois do Decreto. A quantidade e as construções são sorteadas ao abrir.
- Antes de confirmar, o jogador pode recusar o nível de cada construção.
- As escolhas que os níveis abrem entram na fila, uma de cada vez. O nível não soma ao ouro pago no Lote: a Demolição não devolve nada por ele. Os Selos não mudam.

### Dificuldade

Medida pelo bot de balanceamento, com 1.000 runs por política no Brasão 0. O jeito de cada política jogar e o que o relatório mostra estão no `CLAUDE.md`.

| Política | Faixa de vitórias | v9 | v10 | v11 |
|---|---|---|---|---|
| Aleatória | 1% a 5% | 3,2% | 4,8% | 5,6% |
| Gulosa | 38% a 48% | 42,8% | 42,6% | 46,5% |
| Poupadora | 25% a 35% | 29,8% | 25,2% | 29,7% |

- **Aleatória acima da faixa**: em 4.000 runs ela dá 5,8% na v11 e já dava 5,2% antes dela. Mesmo com os Poderes presos ao mínimo de dano e cura, fica em 5,1%, então mexer neles não resolve. Os números não mudaram.

- **Reinado**: em cada política, no máximo 10% das runs que venceram passam da rodada 50, e nenhuma chega à 100. Na v11, passam 0% da aleatória, 2,6% da gulosa e 4,4% da poupadora, e a run mais longa vai à 91. Se ele ficar longo demais, as Ondas dele crescem mais rápido; nenhuma carta ganha teto (ver [ADR 0002](adr/0002-multiplicadores-sem-teto.md)).
- **Nenhuma resposta certa**: nenhum Selo, Pacto, Presságio ou Poder, sozinho, muda a vitória da gulosa em mais de 15 pontos. Na v10, só Sem volta passa um pouco disso: +15,6 pontos em 1.000 runs. Na v11, uma run em que todo Poder sorteado é o mesmo fica entre −15,2 (Cura divina, em 1.000 runs) e +2,4 pontos (Chuva de flechas); os outros passam longe do limite. As Provações ficam fora desta regra: são difíceis de propósito.
- **Fora da faixa**: ajusta-se primeiro o conteúdo mais novo e só depois as Ondas, começando pelas do Reinado.

## 8. Interface

Usa o kit de interface do pacote (papel, madeira, fitas, botões e espadas).

- **Rodada na tela**: o jogador vê a rodada como "Dia" em todo texto ("Dia 12", "Dias sobrevividos", "Recorde: Dia 37"). Código, relatório do bot e este documento continuam com Rodada.
- **Topo**:
  - ouro, Juros previstos e teto da rodada (`120 (+6/6)`; com o Tesouro do Rei, `620 (+62, sem teto)`);
  - fita com o dia e a fase ("Dia 12 · Planejamento"), sem a meta da rodada 15, que aparece no anúncio do chefe;
  - vida do castelo em forma de espada;
  - ícones dos Traços permanentes, com nome e regra ao passar o mouse;
  - o Presságio da run, com a regra ao passar o mouse, e o aviso dele na Batalha: a fase da Maré ou o valor e o tempo da Febre do ouro;
  - prévia da Onda. Com Olhos vendados, ela mostra a Facção, quantos Traços há, os permanentes e o Embargo.
- **Presságio**: a escolha do dia 1 fica no pé da tela, no lugar da Mão, com o Tabuleiro e a Onda à mostra.
- **Planejamento**:
  - a Mão em cartas grandes embaixo, com preço;
  - a Reserva à esquerda da Mão, num quadro com o nome e um ou dois espaços menores que a Mão; a carta guardada volta ao tamanho cheio com o mouse em cima;
  - a câmera enquadra o Tabuleiro no espaço livre, sem a Mão, a Reserva nem a barra do castelo por cima, e volta à posição de antes na Batalha. Mover a câmera ou mudar o zoom desliga o enquadramento até o Tabuleiro crescer;
  - os Decretos e os Pactos em vigor ficam à esquerda, e os ícones encolhem para nunca cobrir "Trocar Mão" nem "Batalhar";
  - quando a Mão e a Reserva não cabem na largura da tela, as cartas encolhem juntas; a maior Mão tem 7 cartas (3, Corte, Cálice, Sem volta e Lendária) ao lado de 2 espaços;
  - arrastar ou clicar para posicionar, com a Área de influência destacada no Tabuleiro;
  - antes de confirmar uma jogada, um movimento, uma Demolição ou uma expansão, o Tabuleiro contorna as Plantas que vão se formar e, tracejadas, as que vão se desfazer;
  - botão "Plantas do reino", acima do Tabuleiro, à esquerda. Abre os quatro desenhos com o bônus de cada um e, enquanto está aberto, todas as Plantas formadas ficam com o contorno;
  - Terrenos da próxima expansão fora da borda, apagados e com borda tracejada. Tocar neles mostra o efeito na Ficha;
  - botões "Trocar Mão (preço)" e "Batalhar", com o aviso do teto de tropas embaixo quando ele corta;
  - Poderes numa grade 2×2 entre o Tabuleiro e a prévia da Onda, sem cobrir a prévia, a Mão nem o maior Tabuleiro.
- **Cantos do Lote**: cada informação tem um lugar fixo no Tabuleiro.
  - em cima, à esquerda: Selo, com o efeito: "+5" na Dourada, "×2" na Gêmea, "−5" na Arrendada, um cadeado na Fincada e os dias que faltam na Efêmera;
  - em cima, à direita: Terreno;
  - embaixo, à esquerda, acima da fita: uma marca de cor por Planta; o contorno dela aparece ao formar e ao passar o mouse ou tocar;
  - à direita, acima da fita: marca dos Alicerces e, em cima dela, a da Vidente, com "+1" ou "×2"; a Ficha do Lote, mesmo vazio, diz a promessa e o dia;
  - embaixo, no centro: nível, com o nome quando é Lendária;
  - o ícone da Melhoria copiada pelo Espelho não ocupa nenhum desses lugares;
  - na Batalha, Selo, Planta e marcas somem, e ficam a construção, o nível e o Terreno;
  - nomes e regras de tudo ficam na Ficha.
- **Batalha**: Poderes embaixo à direita e velocidade 1×/2×/4×.
- **Espólio**:
  - A escolha do inimigo ocupa a tela, com uma carta grande por Facção. Cada uma mostra, de cima para baixo: composição, Traços com a regra escrita, prêmio, chance da carta de Facção e o conjunto com o efeito de cada carta.
  - As cartas do conjunto que já saíram ficam apagadas, com "já saiu", até o ciclo recomeçar.
  - O resultado do dia vira uma barra no topo, com o ouro total, as maiores fontes e a melhor construção. "Ver tudo" abre uma gaveta com o ouro por fonte e o relatório de todas as construções.
  - A opção em Guerra leva uma faixa "Guerra: +1 Traço". Com a Paz são duas cartas, centralizadas.
  - Com Olhos vendados, a carta diz "Composição escondida" e quantos Traços há, e o prêmio já aparece em dobro.
  - Um clique na carta escolhe e segue.
  - No dia de inimigo fixo há uma carta só, com "Continuar": o Embargo do dia ocupa o lugar do Traço, com a regra escrita, os Traços permanentes vêm nas linhas seguintes, e o Decreto e a Arca aparecem como prêmio.
- **Arca**: abre com brilho dourado e a festa da Lendária, em velocidade normal mesmo com o jogo acelerado. O baú se abre, as construções aparecem uma a uma e os Lotes delas se acendem no Tabuleiro. Um toque pula a animação; depois dela, um toque na construção recusa ou aceita o nível, antes de confirmar.
- **Provação na run**: o nome e a regra ficam no topo; no Peso do ouro, com o limite do momento. A Vitória mostra a marca ganha e o que a Maestria liberou, e as telas finais dizem a Casa, a regra e a Provação da run.
- **Telas finais**: Vitória, com "Continuar reinando" e "Encerrar"; Fim do reinado, que diz que o jogador venceu e até que dia reinou; Derrota. Todas mostram a Casa, o Brasão, a Provação e o Presságio da run, as estatísticas e as três Façanhas, com destaque nas que superaram o Perfil, e as duas últimas, o recorde e o Tributo.
- **Pausa**: Continuar, Reiniciar, Sair e, depois da Vitória, "Encerrar reinado".

## 9. Controles

| Entrada | Ação |
|---|---|
| Clique / arrastar carta | Jogar carta no Lote |
| Clique na Reserva com uma carta selecionada | Guardar a carta, ou trocar as duas de lugar |
| Clique numa construção, sem carta selecionada | Abrir o painel com Mover, Subir nível e Demolir |
| Clique no Castelo, sem carta selecionada | Abrir as Obras |
| Arrastar construção | Mover para outro Lote |
| Clique direito / Esc | Cancelar posicionamento, fechar o painel da construção ou das Obras |
| 1–4 | Poderes na Batalha |
| Espaço | Batalhar / alternar velocidade |
| R | Trocar a Mão |
| WASD / roda do mouse | Câmera e zoom |
| Esc | Pausa |

## 10. Entre runs

O loop entre runs dá variedade e um objetivo de longo prazo sem virar grind: o poder ganho é limitado pelos Espaços de Relíquia e compensado pelos Brasões.

```
Conselho → Run → Tributo → Conselho
```

- **Perfil**: salvo em disco; guarda Relíquias conquistadas, Casas liberadas, vitórias com cada Casa, o maior Brasão vencido em cada Provação, Fusões descobertas, maior Brasão vencido, recorde (maior dia alcançado), Façanhas e contadores de marcos.
- **Conselho**: antes de cada run, o jogador escolhe a Casa e uma das regras liberadas dela, o Brasão (até o maior liberado), as Relíquias que cabem nos Espaços e, se quiser, uma Provação. A tela tem três abas, Reino, Provações e Crônicas, e "Começar" fica visível em todas. O Conselho abre sempre na aba Reino: a aba escolhida não é guardada no Perfil.
- **Crônicas**: a terceira aba do Conselho. Mostra as Façanhas e o Códice.
- **Códice**: um espaço para cada Fusão do jogo, na ordem do catálogo, em 6 colunas, com a contagem de descobertas sobre o total. A Fusão descoberta mostra a carta e os Ingredientes, e o efeito aparece ao passar o mouse. A não descoberta mostra uma silhueta com "?", sem nome, Ingrediente nem pista. O Códice só lê o catálogo de Fusões e o Perfil; as Fusões descobertas antes de ele existir já aparecem.
- **Façanhas**: três recordes de feito, numa tabela só para qualquer Brasão. A tela final mostra os valores da run e destaca os que superaram o Perfil; eles são gravados junto com o recorde de dia, no fim de verdade da run, então fechar o jogo no meio do Reinado perde as duas coisas.
  - **Maior golpe**: o dano de um único acerto de tropa, Torre, Torreão ou Poder num inimigo, depois das reduções e do Escudo e sem cortar pela vida que restava. Reações (explosões, Golpe de misericórdia, Brasas) e a Exaustão não contam; a cadeia do Poder Explosão conta, porque vale como dano de Poder.
  - **Maior cadeia**: quantos abates as reações de um mesmo gatilho causaram, mesmo espalhados por vários quadros. O gatilho é um abate, a morte de uma tropa com Morte explosiva ou um Escudo quebrado com Retribuição, e ele próprio não entra na conta. Cada uso da Explosão com 20 cópias também abre uma cadeia, e nela contam todos os abates, os da própria Explosão e os das que vêm dela. A morte de uma tropa abre sempre uma cadeia nova. A reação descartada pelo teto de pendentes só encerra a cadeia.
  - **Mais ouro num Espólio**: o total recebido num só Espólio, somando todas as fontes.
- **Tributo**: uma vez por run, no fim de verdade (derrota, ou ao encerrar depois da Vitória), o jogador escolhe 1 entre 3 Relíquias que ainda não tem. O desempenho (rodadas vencidas, inclusive as do Reinado, vitória e Brasão) aumenta a chance de opções raras e lendárias.
- **Relíquias**: comuns, raras e lendárias. A maioria muda o começo ou o ritmo da run; algumas são trocas (ganha algo, perde algo). Repetidas não saem.
- **Espaços de Relíquia**: 1 no início; +1 na primeira vitória; +1 na primeira vitória no Brasão III.
- **Brasões**: do 0 ao V, cumulativos. Vencer no Brasão N libera o N+1. Cada Brasão soma uma regra adversa: inimigos mais resistentes, castelo mais frágil, entradas extras desde o início, Ondas maiores, trocas de Mão mais caras.
- **Casas**: cada uma define a construção inicial e uma regra própria. A Casa do Ferro começa liberada; as outras são liberadas por marcos do Perfil.

### Tela do Conselho

- Três abas: Reino, Provações e Crônicas. O Conselho continua abrindo no Reino.
- **Reino**: as quatro Casas em cartões grandes, cada uma com a contagem de vitórias, o próximo marco e as duas regras lado a lado. Embaixo, Brasão e Relíquias.
- **Provações**: à esquerda, "Nenhuma" e as seis Provações, com a regra e a marca do maior Brasão de cada uma. À direita, os oito Presságios, só para consulta; o bloqueado mostra o nome e o marco que o libera, sem a regra.
  - Antes da 1ª Vitória, a aba já existe, com "Fechadas" e "Vença uma run para abrir as Provações", sem os nomes nem as regras delas.
- Um resumo da run (Casa e regra, Brasão, Provação e Relíquias) fica ao lado de "Começar" em todas as abas.
- Ao abrir o Conselho, a Provação volta para "Nenhuma" e a regra da Casa, para a original.
- Quem venceu as seis Provações ganha o título **Coroa Inabalável**, em dourado, embaixo de "Conselho", em todas as abas.

### Maestria de Casa

- O Perfil conta as vitórias com cada Casa, em qualquer Brasão. A contagem começa do zero.
- Os marcos liberam só variedade (ver [ADR 0003](adr/0003-progresso-entre-runs-so-variedade.md)).
  - **1ª vitória**: a regra alternativa da Casa. No Conselho, o jogador escolhe uma das duas; a alternativa substitui a original.
  - **3ª vitória**: a carta exclusiva da Casa, que só entra no sorteio quando ela é a Casa jogada.
- A Maestria e a escolha da regra aparecem no cartão da própria Casa, no Conselho.

| Casa | Regra alternativa | Carta exclusiva |
|---|---|---|
| Ferro | Quartel e Lançaria custam metade; Arquearia e Monastério custam o dobro | Muralha viva (Decreto): a Linha de frente ganha vida igual a 10% da vida do castelo |
| Arco | Começa com uma Torre no lugar da Arquearia; Torres com +20% de alcance | Olho de águia (Decreto): a flecha causa mais dano quanto mais longe o alvo |
| Moeda | Abates pagam ouro em dobro; não há Juros | Mesada (Decreto): a primeira carta jogada em cada Planejamento custa metade |
| Fé | A Égide vale desde o início; os monges curam 25% menos | Procissão (Decreto): cada monge vivo no fim da Batalha cura 1% do castelo |

- As cartas exclusivas estão em "Cartas".
- **Arco, com a Torre no começo**: um Tabuleiro só com Torres não conta como tropas eliminadas. A Batalha segue até a Onda ou o castelo cair.
- **Preço do Ferro**: a regra muda o preço da tabela, antes do Selo.
- Com a regra alternativa da Moeda, que não tem Juros, os dois Pactos do Agiota não são oferecidos, e Usura e Banco real não são sorteados. A Bolsa do Usurário e o Pacto do Avarento ficam apagados no Conselho, com o motivo, e o Cofre real do Mercado, na escolha de Aprimoramento. O Tesouro do Rei fica fora de alcance, porque precisa da Usura. A Dourada e a Pensão continuam pagando, e os abates dos convertidos pagam em dobro como os outros.

### Provações

- Uma regra adversa opcional, uma por run, escolhida no Conselho. Abrem na 1ª Vitória. Casa, Brasão, Relíquias e Presságio continuam livres, e não há seed fixa.

| Provação | Regra |
|---|---|
| Peso do ouro | Nenhum golpe causa mais dano que o ouro guardado naquele momento, com mínimo de 10 |
| Sem lei | Nenhum Decreto na run |
| Inflação | Cada carta comprada encarece as próximas em 1 de ouro |
| Mão única | Só dá para jogar 2 cartas por dia, contando as da Reserva |
| Terra arrasada | No Espólio, a construção de maior nível perde 1 nível, até o mínimo de 1 |
| Reino de vidro | O castelo tem metade da vida, e nada o cura |

- **Vitória**: derrubar o primeiro Chefe grava a marca da Provação no Perfil, com o maior Brasão em que ela foi vencida. A run conta como qualquer outra para Maestria, Brasão, recorde, Façanhas e Tributo. A regra continua valendo no Reinado.
- **Prêmio**: só a marca (ver [ADR 0003](adr/0003-progresso-entre-runs-so-variedade.md)). Vencer as seis dá o título Coroa Inabalável no Conselho.
- **Peso do ouro**: vale para tropas, Torres, Torreão e Poderes; reações em cadeia ficam de fora, menos a cadeia do Poder Explosão, que vale como dano de Poder. O ouro dos abates sobe o limite durante a Batalha, com o número à mostra no topo da tela. O golpe que abate na hora também respeita o limite.
- **Sem lei**: Decretos não saem em lugar nenhum, nem os de Facção e os exclusivos das Casas. O prêmio de Decreto do Espólio vira expansão ou, com o Tabuleiro cheio, 1 Rara; a escolha pós-elite, também a do Reinado, vira 1 Rara garantida, e a Arca abre sem esperar escolha. Pactos que dão Decreto e o Selo Real não são oferecidos. A Chancelaria não pode ser comprada. A Guerra do Arauto só aceita Facção que ainda dá carta. A Égide da regra da Casa da Fé continua.
- **Inflação**: o aumento entra depois de tudo o que muda o preço (a regra da Casa, o Selo e a Mesada), então nenhum Selo o multiplica.
- **Mão única**: a Mão mostra quantas cartas ainda cabem no dia. A carta de Facção e a da Reserva contam; trocar a Mão e as Obras, não.
- **Terra arrasada**: no empate de nível, perde a construção mais antiga. A Tela do Espólio diz qual foi, e o relatório mostra o nível com que ela lutou. Especialização, Doutrina e as outras escolhas feitas ficam, e o marco volta sozinho quando o nível voltar. O Efêmero que some naquele Espólio sai antes da conta. A carta Fincada também perde nível, e o ouro que a Demolição devolve não muda.
- **Reino de vidro**: o Reparo e as outras cartas que só curam o castelo não saem, e a cura da Abadessa não é oferecida. O prêmio de reparo vira ouro. A recuperação da Casa da Fé não funciona. As Muralhas continuam somando vida máxima, sem curar, e o painel de Obras avisa.
- **Fusões**: a que pede um Decreto fora da run não dá dica nem brilho de Ingrediente. Vale para a Sem lei e para a Usura na Moeda sem Juros.
- **Embargo Portões fechados com a Mão única**: a carta recusada mostra o motivo do Embargo.
- As outras combinações ficam livres, mesmo as muito difíceis.

## 11. v9: profundidade da run

Implementada. As regras estão nas seções dos próprios assuntos: Doutrinas e Ápice com as construções, Fusões e cartas que multiplicam, copiam e crescem com as cartas, Códice e Façanhas em "Entre runs". O bot de balanceamento está descrito no `CLAUDE.md`.

## 12. v10: variedade

Implementada. As regras estão nas seções dos próprios assuntos: o calendário da run, os Presságios e a Audiência em "Estrutura da run"; Plantas, Terrenos, Demolição e Obras de segundo grau em "Tabuleiro"; o teto de tropas vivas em "Unidades"; Selos, cartas de Facção, cartas exclusivas das Casas e as cinco Fusões novas em "Cartas"; Embargo, Arca e a dificuldade em "Ondas"; as telas novas em "Interface"; a Tela do Conselho, a Maestria de Casa e as Provações em "Entre runs". O bot de balanceamento está descrito no `CLAUDE.md`.

## 13. Depois do MVP

- Mais combinações de inimigos (variações dentro das Facções).
- Desafio diário com seed fixa.
- PvP assíncrono.
- Som e música.

## 14. Fora do escopo

- Controle direto de tropas.
- Coleta de recursos.
- Construção livre no mapa.
- Multiplayer em tempo real.
