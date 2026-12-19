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
O grau de uma construção, de 1 a 3, que sobe ao jogar a mesma carta de construção em cima dela.
_Evitar_: tier, rank, estrela

**Especialização**:
A escolha, entre duas opções, que uma construção ganha ao chegar ao nível 3.
_Evitar_: evolução, classe, ramo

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

**Facção**:
A cor e a composição de uma Onda; o jogador escolhe a facção da próxima rodada no Espólio.
_Evitar_: reino inimigo, time

**Vazamento**:
O dano que o castelo sofre quando todas as tropas do jogador caem e ainda restam inimigos.
_Evitar_: dano residual, overflow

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
