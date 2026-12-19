# Juego

Jogo 2D medieval de construção de reino com cartas e batalhas automáticas. O jogador monta um tabuleiro de construções ao redor do castelo e assiste às suas tropas enfrentarem ondas de inimigos, rodada após rodada.

## Estrutura da partida

**Run**:
Uma partida inteira, do início até a vitória (derrotar o chefe da última rodada) ou a derrota (castelo destruído).
_Evitar_: partida, jogo, sessão

**Rodada**:
A unidade de progresso da run, composta por Planejamento, Batalha e Espólio, nessa ordem.
_Evitar_: turno, fase, nível

**Planejamento**:
Fase da rodada, sem cronômetro, em que o jogador vê a Mão, joga cartas no Tabuleiro e decide quando começar a Batalha.
_Evitar_: loja, preparação, fase de construção

**Batalha**:
Fase da rodada em que os Esquadrões saem das construções e lutam sozinhos contra a Onda; o jogador só usa Poderes e controla a velocidade.
_Evitar_: cerco, combate, defesa

**Espólio**:
Fase final da rodada: o jogador recebe ouro, vê o relatório da Batalha e escolhe o inimigo da próxima rodada.
_Evitar_: recompensa, resumo, loot

## Reino

**Castelo**:
A construção central do jogador; sua vida persiste entre rodadas, não se recupera sozinha e, quando chega a zero, a run termina em derrota.
_Evitar_: base, fortaleza, núcleo

**Tabuleiro**:
A grade de Lotes ao lado do castelo onde o jogador posiciona construções; começa pequena e cresce com cartas.
_Evitar_: grid, mapa, território

**Lote**:
Uma casa do Tabuleiro; recebe no máximo uma construção.
_Evitar_: slot, célula, terreno

**Construção**:
Estrutura posicionada num Lote; as de tropa geram um Esquadrão a cada Batalha, as outras têm efeitos próprios.
_Evitar_: prédio, edifício, estrutura

**Nível**:
O grau de uma construção, de 1 a 3, que sobe ao jogar a mesma carta de construção em cima dela; o nível 2 traz um Aprimoramento e o nível 3 uma Especialização.
_Evitar_: tier, rank, estrela

**Aprimoramento**:
A escolha, entre duas opções, de um bônus pequeno de atributo que uma construção ganha ao chegar ao nível 2; não muda o comportamento.
_Evitar_: perk, upgrade, Melhoria

**Especialização**:
A escolha, entre três opções, que uma construção ganha ao chegar ao nível 3 e que muda o comportamento dela.
_Evitar_: evolução, classe, ramo

**Ficha**:
O painel que aparece ao passar o mouse num Lote ocupado: mostra o que há nele e, numa construção, os efeitos que ela recebe somados por atributo e com a origem de cada um.
_Evitar_: tooltip, detalhes, inspeção

**Área de influência**:
Os Lotes afetados por uma Melhoria, num dos formatos Cruz, Diagonais, Linha, Coluna ou Anel.
_Evitar_: aura, alcance, raio

## Unidades

**Tropa**:
Unidade de combate do jogador: guerreiro, lanceiro, arqueiro ou monge.
_Evitar_: soldado, unidade (quando o sentido é só do jogador)

**Esquadrão**:
O grupo de tropas que uma construção gera no início de cada Batalha; quem morre volta na Batalha seguinte.
_Evitar_: pelotão, grupo, time

**Onda**:
Os inimigos de uma rodada; fica mais forte a cada rodada e a última traz um chefe.
_Evitar_: horda, leva

**Investida**:
Cada grupo de inimigos que entra em sequência dentro de uma mesma Onda.
_Evitar_: leva, horda, grupo

**Papel**:
A conduta de um inimigo na Batalha, independente do seu tipo: comum (enfrenta as tropas), Corredor (ignora as tropas e vai ao castelo) ou Sitiante (prioriza torres e construções); a Facção define a proporção de cada Papel.
_Evitar_: classe, comportamento, tipo

**Facção**:
A cor e a composição de uma Onda; o jogador escolhe a facção da próxima rodada no Espólio.
_Evitar_: reino inimigo, time

**Vazamento**:
O dano que o castelo sofre quando todas as tropas do jogador caem e ainda restam inimigos.
_Evitar_: dano residual, overflow

**Linha de reunião**:
A linha à frente do Tabuleiro onde a linha de frente das tropas espera a Onda e para onde volta quando não há inimigo a interceptar.
_Evitar_: rally, ponto de encontro, base

**Zona de interceptação**:
A faixa além da Linha de reunião até onde as tropas avançam para enfrentar inimigos; quem passa dela rumo ao castelo faz as tropas recuarem para defendê-lo.
_Evitar_: alcance, área de ataque

**Linha de frente**:
Os guerreiros e lanceiros de um lado, que formam a parede do Choque de linhas.
_Evitar_: vanguarda, tanques

**Retaguarda**:
Os arqueiros e monges, que ficam atrás da Linha de frente e não lutam corpo a corpo.
_Evitar_: backline, suporte

**Choque de linhas**:
O encontro das frentes dos dois lados, em que cada um empurra o outro e a frente mais pesada faz a outra recuar aos poucos.
_Evitar_: bolo, tumulto, melee

**Peso**:
A força com que uma unidade empurra e resiste no Choque de linhas; depende do tipo da unidade.
_Evitar_: massa, força, empurrão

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

**Melhoria**:
Carta posicionada num Lote vazio que afeta as construções na sua Área de influência.
_Evitar_: buff, aura, passiva

**Decreto**:
Carta de regra global e permanente para a run (ex.: aliados explodem ao morrer).
_Evitar_: lei, passiva, relíquia

**Poder**:
Carta que concede uma habilidade ativa usada durante a Batalha, com usos que recarregam a cada rodada.
_Evitar_: magia, feitiço, skill

**Dádiva**:
Carta de efeito único aplicado ao ser jogada (ex.: curar o castelo, ganhar ouro).
_Evitar_: bônus, presente

**Raridade**:
O quão difícil é uma carta sair na Mão: Comum, Incomum, Rara ou Lendária.
_Evitar_: tier, qualidade

**Fusão**:
A receita que combina Ingredientes que o jogador já tem e libera uma carta Lendária; é secreta até ser descoberta pela primeira vez.
_Evitar_: evolução, combo, receita (como termo solto)

**Ingrediente**:
Uma construção, Melhoria, Decreto ou Poder exigido por uma Fusão.
_Evitar_: requisito, componente

**Lendária**:
A carta de maior Raridade; só aparece quando o jogador reúne os Ingredientes de uma Fusão, é de um dos tipos de carta existentes e, ao ser jogada, transforma o Ingrediente que está no Tabuleiro.
_Evitar_: épica, mítica, fusionada

## Entre runs

**Perfil**:
O progresso guardado entre runs: Relíquias conquistadas, Casas liberadas, Fusões descobertas e o maior Brasão vencido.
_Evitar_: save, conta, progresso

**Conselho**:
A tela antes de cada run em que o jogador escolhe a Casa e o Brasão e equipa as Relíquias.
_Evitar_: menu, lobby, preparação

**Casa**:
A linhagem escolhida no Conselho; define a construção inicial e uma regra própria que vale a run inteira.
_Evitar_: rei, classe, personagem, facção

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

## Ambiguidades resolvidas

- "Casa" é só a linhagem escolhida no Conselho. A construção que dá +1 tropa aos vizinhos se chama **Alojamento**.
- "Horda" é a Onda; cada grupo que entra em sequência dentro dela é uma **Investida**.
