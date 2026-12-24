# Juego

Jogo 2D medieval de construção de reino com cartas e batalhas automáticas. O jogador monta um tabuleiro de construções ao redor do castelo e assiste às suas tropas enfrentarem ondas de inimigos, rodada após rodada.

## Estrutura da partida

**Run**:
Uma partida inteira, do início até o castelo cair ou o jogador encerrar depois da Vitória.
_Evitar_: partida, jogo, sessão

**Vitória**:
O marco de derrotar o Chefe da rodada 15; vale mesmo que o castelo caia depois.
_Evitar_: fim da run, zerar

**Reinado**:
O trecho opcional da run depois da Vitória, em que o jogador continua, com dificuldade cada vez maior, até o castelo cair.
_Evitar_: modo infinito, endless, pós-jogo

**Rodada**:
A unidade de progresso da run, composta por Planejamento, Batalha e Espólio, nessa ordem; o jogador a vê na tela como "Dia".
_Evitar_: turno, fase, nível, dia (é só o texto mostrado)

**Planejamento**:
Fase da rodada, sem cronômetro, em que o jogador vê a Mão, joga cartas no Tabuleiro e decide quando começar a Batalha.
_Evitar_: loja, preparação, fase de construção

**Batalha**:
Fase da rodada em que os Esquadrões saem das construções e lutam sozinhos contra a Onda; o jogador só usa Poderes e controla a velocidade.
_Evitar_: cerco, combate, defesa

**Audiência**:
O momento do Planejamento em que um visitante oferece dois Pactos e o jogador aceita um ou recusa.
_Evitar_: evento, encontro, mercador

**Pacto**:
A oferta de um visitante numa Audiência, com um ganho e um custo.
_Evitar_: barganha, contrato, maldição

**Visitante**:
Quem abre a Audiência e oferece os dois Pactos; são dez, e nenhum volta antes de todos os possíveis terem vindo.
_Evitar_: NPC, vendedor, Embaixador (que é um deles)

**Espólio**:
Fase final da rodada: o jogador recebe ouro, vê o relatório da Batalha e escolhe o inimigo da próxima rodada.
_Evitar_: recompensa, resumo, loot

**Presságio**:
Uma regra escolhida no dia 1, entre três ou nenhuma, que muda a run inteira.
_Evitar_: mutação, modificador, profecia, Traço

## Reino

**Castelo**:
A construção central do jogador; sua vida persiste entre rodadas, não se recupera sozinha e, quando chega a zero, a run termina em derrota.
_Evitar_: base, fortaleza, núcleo

**Obra**:
Melhoria permanente do Castelo para a run, comprada direto com ouro no Planejamento, sem passar pela Mão; as de segundo grau só abrem no Reinado.
_Evitar_: upgrade do castelo, Melhoria, Construção

**Tabuleiro**:
A grade de Lotes ao lado do castelo onde o jogador posiciona construções; começa pequena e cresce com cartas.
_Evitar_: grid, mapa, território

**Lote**:
Uma casa do Tabuleiro; recebe no máximo uma construção.
_Evitar_: slot, célula, terreno

**Terreno**:
O que um Lote ganho na expansão tem de especial: Bosque, Veio de ouro ou Pasto.
_Evitar_: bioma, solo, Lote (que é a casa do Tabuleiro)

**Planta**:
Um desenho formado pelas construções no Tabuleiro que dá um bônus: Fileira, Praça, Guarnição ou Pátio.
_Evitar_: padrão, combo, formação (que é a da Batalha)

**Construção**:
Estrutura posicionada num Lote; as de tropa geram um Esquadrão a cada Batalha, as outras têm efeitos próprios.
_Evitar_: prédio, edifício, estrutura

**Nível**:
O grau de uma construção, sem limite; o nível 2 traz um Aprimoramento, o 3 uma Especialização, o 5 uma Doutrina e o 8 o Ápice dela; os outros só atributos.
_Evitar_: tier, rank, estrela

**Aprimoramento**:
A escolha, entre duas opções, de um bônus pequeno de atributo que uma construção ganha ao chegar ao nível 2; não muda o comportamento.
_Evitar_: perk, upgrade, Melhoria

**Especialização**:
A escolha, entre três opções, que uma construção ganha ao chegar ao nível 3 e que muda o comportamento dela.
_Evitar_: evolução, classe, ramo

**Doutrina**:
A escolha, entre duas opções próprias da Especialização, que uma construção ganha ao chegar ao nível 5.
_Evitar_: ramo, talento, evolução, perk

**Ápice**:
O remate sem escolha que uma construção ganha no nível 8 e que amplifica a Doutrina dela.
_Evitar_: ultimate, forma final, capstone

**Demolição**:
A retirada de uma construção ou Melhoria do Tabuleiro pelo jogador, que libera o Lote e devolve parte do ouro gasto nele.
_Evitar_: venda, sacrifício, destruição

**Ficha**:
O painel que aparece ao passar o mouse num Lote ocupado: mostra o que há nele e, numa construção, os efeitos que ela recebe somados por atributo e com a origem de cada um.
_Evitar_: tooltip, detalhes, inspeção

**Área de influência**:
Os Lotes afetados por uma Melhoria, num dos formatos Cruz, Diagonais, Linha, Coluna, Anel ou Acima (só o Lote de cima).
_Evitar_: aura, alcance, raio

## Unidades

**Tropa**:
Unidade de combate do jogador: guerreiro, lanceiro, arqueiro ou monge.
_Evitar_: soldado, unidade (quando o sentido é só do jogador)

**Esquadrão**:
O grupo de tropas que uma construção gera no início de cada Batalha; quem morre volta na Batalha seguinte.
_Evitar_: pelotão, grupo, time

**Convertido**:
Um inimigo morto que volta lutando do lado do jogador até cair ou a Batalha acabar; ocupa vagas próprias, fora do teto de tropas.
_Evitar_: traidor, recruta, tropa invocada

**Onda**:
Os inimigos de uma rodada, que entram juntos pela direita como um único exército de até 250; fica mais forte a cada rodada.
_Evitar_: horda, leva

**Chefe**:
Um inimigo único com regra própria que lidera a Onda das rodadas 15, 20, 25 e assim por diante; se sobreviver à Batalha, volta na rodada seguinte com a vida que sobrou.
_Evitar_: boss, elite, rei

**Revanche**:
A nova Batalha contra o Chefe que sobreviveu, na rodada seguinte e com a vida que sobrou; repete até ele ou o castelo cair.
_Evitar_: segunda chance, retorno, repetição

**Reforços**:
Os inimigos que o Profeta chama durante a Batalha; são só isso, nunca a força a mais de uma Onda.
_Evitar_: invocação, leva, reforçados

**Força extra**:
A vida e o dano a mais que um lado recebe quando teria mais unidades do que o limite de 250 em campo; nas tropas, vale também para a cura.
_Evitar_: reforço, reforçados, fortalecimento

**Papel**:
A conduta de um inimigo na Batalha, independente do seu tipo: comum (enfrenta as tropas), Corredor (ignora as tropas e vai ao castelo) ou Sitiante (prioriza torres e construções); a Facção define a proporção de cada Papel.
_Evitar_: classe, comportamento, tipo

**Facção**:
A cor e a composição de uma Onda; o jogador escolhe a facção da próxima rodada no Espólio.
_Evitar_: reino inimigo, time

**Carta de Facção**:
Uma carta do conjunto de uma Facção, que só pode aparecer na Mão depois de eliminar uma Onda dela.
_Evitar_: despojo, saque, troféu, carta exclusiva (que é a da Casa)

**Conjunto da Facção**:
As cartas de Facção de uma mesma Facção: Vermelha, Amarela ou Roxa; a Preta não tem.
_Evitar_: baralho, coleção, pool

**Traço**:
Uma regra extra que vale para todos os inimigos de uma Onda, independente da Facção e do Papel.
_Evitar_: modificador, afixo, mutador

**Traço permanente**:
Um Traço que o jogador escolhe ao derrotar um Chefe e que vale para todas as Ondas seguintes da run, somado aos Traços do Espólio.
_Evitar_: maldição, praga

**Embargo**:
Uma proibição, anunciada antes, que vale só na Batalha de uma elite ou de um Chefe do Reinado.
_Evitar_: lei, decreto, maldição, Traço

**Arca**:
O prêmio de uma elite ou de um Chefe do Reinado que dá um nível a construções sorteadas.
_Evitar_: baú (Baú de ouro é uma Dádiva), tesouro, loot

**Escudo**:
Vida extra temporária de uma tropa, criada pela cura que sobra; absorve dano antes da vida e some no fim da Batalha.
_Evitar_: barreira, armadura, vida extra

**Vazamento**:
O dano que o castelo sofre quando todas as tropas do jogador caem e ainda restam inimigos.
_Evitar_: dano residual, overflow

**Linha central**:
O meio do campo, entre o Tabuleiro e a entrada dos inimigos, onde os dois exércitos formam frente a frente.
_Evitar_: meio, centro, rally, Linha de reunião

**Formação**:
O começo da Batalha, em que os dois exércitos se posicionam dos lados da Linha central, com a Linha de frente na frente e a Retaguarda atrás conforme o alcance; ninguém ataca durante a Formação.
_Evitar_: preparação, posicionamento, setup

**Grito**:
O sinal que encerra a Formação e libera a luta.
_Evitar_: largada, início, "ao ataque" (é só o texto mostrado)

**Em chamas**:
A marca temporária que o dano de fogo deixa num inimigo; não causa dano sozinha e serve de gatilho para as Doutrinas de fogo.
_Evitar_: queimadura, queimando, veneno

**Exaustão**:
O estado que toma conta da Batalha longa demais: a cura para e todos, menos o Chefe, perdem vida cada vez mais rápido.
_Evitar_: morte súbita, fadiga, timeout

**Linha de frente**:
Os guerreiros e lanceiros de um lado, que formam a parede do Choque de linhas.
_Evitar_: vanguarda, tanques

**Retaguarda**:
Os arqueiros e monges, que ficam atrás da Linha de frente e não lutam corpo a corpo.
_Evitar_: backline, suporte

**Choque de linhas**:
O encontro das Linhas de frente dos dois lados depois do Grito, em que cada unidade bate no inimigo mais próximo.
_Evitar_: bolo, tumulto, melee

## Economia

**Ouro**:
O único recurso; vem da renda fixa, dos abates, dos juros e de construções, e paga as cartas.
_Evitar_: dinheiro, moeda, recurso

**Juros**:
O ouro extra recebido no Espólio por ouro guardado, com teto.
_Evitar_: rendimento, bônus de poupança

## Cartas

**Carta**:
O que o jogador joga no Planejamento: Construção, Melhoria, Decreto, Poder ou Dádiva.
_Evitar_: card, upgrade, perk

**Mão**:
As cartas sorteadas a cada Planejamento; as não jogadas são descartadas ao começar a Batalha.
_Evitar_: oferta, loja, opções

**Selo**:
Uma marca sorteada numa carta da Mão que muda o preço ou o efeito dela: Dourada, Gêmea, Efêmera, Arrendada ou Fincada.
_Evitar_: edição, variante, encantamento

**Reserva**:
O espaço, fora da Mão, onde o jogador guarda uma carta para uma rodada seguinte; começa com um lugar e uma Obra abre o segundo. A carta fica lá até ser jogada ou substituída.
_Evitar_: banco, congelar, travar

**Melhoria**:
Carta posicionada num Lote vazio que afeta as construções na sua Área de influência.
_Evitar_: buff, aura, passiva

**Espelho**:
Melhoria que repete a Melhoria do Lote imediatamente à esquerda, com a Área de influência da copiada contada a partir do próprio Lote; sem Melhoria à esquerda, não faz nada.
_Evitar_: clone, duplicador, reflexo

**Decreto**:
Carta de regra global e permanente para a run (ex.: aliados explodem ao morrer).
_Evitar_: lei, passiva, relíquia

**Poder**:
Carta que concede uma habilidade ativa usada durante a Batalha, com usos que recarregam a cada rodada. Cada carta igual jogada soma uma cópia: até a 5ª dá mais um uso; depois, mais força.
_Evitar_: magia, feitiço, skill

**Força do Poder**:
O quanto as cópias além da 5ª multiplicam o efeito de um Poder: +20% cada, sem limite.
_Evitar_: nível do Poder, potência

**Marco**:
O efeito novo que um Poder ganha ao chegar a 5, 10 e 20 cópias, somado aos marcos anteriores.
_Evitar_: Ápice (é das construções), nível, bônus de cópia

**Golpe de referência**:
O maior dano por golpe entre os Esquadrões e as Torres do Tabuleiro, medido no Grito. A Chuva de flechas, o Incêndio e a Explosão batem em múltiplos dele. Na carta, é "seu golpe mais forte".
_Evitar_: dano base, golpe máximo

**Dádiva**:
Carta de efeito único aplicado ao ser jogada (ex.: curar o castelo, ganhar ouro).
_Evitar_: bônus, presente

**Raridade**:
O quão difícil é uma carta sair na Mão: Comum, Incomum, Rara ou Lendária.
_Evitar_: tier, qualidade

**Arquétipo**:
A família de cartas que alimentam o mesmo gatilho: Morte, Abate, Cura ou Ouro; não aparece para o jogador e só pesa no sorteio.
_Evitar_: sinergia, tema, classe, build

**Fusão**:
A receita que combina Ingredientes que o jogador já tem e libera uma carta Lendária; é secreta até ser descoberta pela primeira vez.
_Evitar_: evolução, combo, receita (como termo solto)

**Ingrediente**:
Uma construção, Doutrina, Melhoria, Decreto, Poder ou Planta exigido por uma Fusão.
_Evitar_: requisito, componente

**Lendária**:
A carta de maior Raridade; só aparece quando o jogador reúne os Ingredientes de uma Fusão, é de um dos tipos de carta existentes e, ao ser jogada, transforma o Ingrediente que está no Tabuleiro.
_Evitar_: épica, mítica, fusionada

## Entre runs

**Perfil**:
O progresso guardado entre runs: Relíquias conquistadas, Casas liberadas, Fusões descobertas, Façanhas, o maior Brasão vencido, a Maestria de cada Casa e as marcas das Provações.
_Evitar_: save, conta, progresso

**Conselho**:
A tela antes de cada run em que o jogador escolhe a Casa, a regra dela, o Brasão e a Provação e equipa as Relíquias.
_Evitar_: menu, lobby, preparação

**Casa**:
A linhagem escolhida no Conselho; define a construção inicial e uma regra, a original ou a alternativa, que vale a run inteira.
_Evitar_: rei, classe, personagem, facção

**Maestria**:
O progresso de uma Casa no Perfil, contado em vitórias com ela, que libera uma regra alternativa e uma carta exclusiva, que só sai quando ela é a Casa da run.
_Evitar_: nível da Casa, experiência, árvore

**Relíquia**:
Bônus permanente conquistado no fim de uma run e equipado no Conselho; vale a run inteira em que estiver equipado.
_Evitar_: perk, buff, talento, Decreto

**Espaço de Relíquia**:
A quantidade de Relíquias que podem ser equipadas numa run; aumenta com marcos do Perfil.
_Evitar_: slot

**Tributo**:
A escolha de uma entre três Relíquias ao fim de cada run, vencida ou perdida; quanto melhor o desempenho, mais raras as opções.
_Evitar_: recompensa, drop, loot

**Brasão**:
Nível de dificuldade escolhido no Conselho; cada Brasão soma uma regra adversa às anteriores e é liberado ao vencer uma run no Brasão anterior.
_Evitar_: dificuldade, ascensão, coroa, heat

**Provação**:
Uma regra adversa opcional, escolhida no Conselho, que deixa uma marca no Perfil quando a run chega à Vitória.
_Evitar_: desafio, conquista, Brasão, Façanha

**Crônicas**:
A aba do Conselho que reúne o Códice e as Façanhas; as outras são Reino e Provações, com as escolhas da run.
_Evitar_: estatísticas, histórico, coleção

**Códice**:
A lista de todas as Fusões na aba Crônicas; as descobertas aparecem inteiras e as outras, como silhuetas.
_Evitar_: coleção, enciclopédia, bestiário

**Façanha**:
Um recorde de feito guardado no Perfil: maior golpe, maior cadeia ou mais ouro num Espólio.
_Evitar_: conquista, achievement, recorde (que é só o maior dia alcançado)

## Ambiguidades resolvidas

- "Pacto" é só a oferta de uma Audiência. "Pacto de sangue" (Decreto) e "Pacto do Avarento" (Relíquia) são nomes de cartas e não são Pactos.
- "Casa" é só a linhagem escolhida no Conselho. A construção que dá +1 tropa aos vizinhos se chama **Alojamento**.
- "Horda" é a Onda, que entra inteira de uma vez.
- Facção é a composição da Onda, Papel é a conduta de cada inimigo e Traço é a regra extra da Onda inteira; os três são independentes.
