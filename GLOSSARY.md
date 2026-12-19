# Juego

RTS 2D medieval em que o jogador defende seu castelo contra ondas de inimigos ao longo de rodadas, evoluindo entre elas com cartas.

## Estrutura da partida

**Run**:
Uma partida inteira, do início até a vitória (sobreviver à última rodada) ou a derrota (castelo destruído).
_Evitar_: partida, jogo, sessão

**Rodada**:
A unidade de progresso da run, composta por Preparação, Cerco e Escolha de carta, nessa ordem.
_Evitar_: turno, fase, nível

**Preparação**:
Fase da rodada, em tempo real e com cronômetro, em que o jogador coleta recursos, constrói e treina tropas.
_Evitar_: fase de construção, build phase

**Cerco**:
Fase da rodada em que uma onda avança contra o castelo e as construções do jogador.
_Evitar_: ataque (reservado ao golpe de uma unidade), combate, batalha, defesa

**Escolha de carta**:
Fase final da rodada em que o jogador escolhe uma carta da oferta, troca a oferta ou pula a escolha.
_Evitar_: draft, loja, recompensa

## Mundo

**Castelo**:
A construção central do jogador; sua vida persiste entre rodadas e, quando chega a zero, a run termina em derrota.
_Evitar_: base, fortaleza, núcleo

**Onda**:
O grupo de inimigos que ataca numa rodada; fica mais forte a cada rodada e a última traz um chefe.
_Evitar_: horda, leva, inimigos da rodada

**Recurso**:
Ouro, madeira ou carne, coletados por peões e gastos em construções e unidades.
_Evitar_: dinheiro, moeda

**Fonte**:
Objeto do mapa de onde um peão extrai um recurso: pedra de ouro, árvore ou ovelha; cada uma tem quantidade limitada.
_Evitar_: nó, jazida, mina

**Carga**:
A quantidade de um recurso que um peão carrega de uma fonte até o castelo numa viagem.
_Evitar_: pacote, lote

**Manutenção**:
A carne que cada unidade consome no fim de cada rodada.
_Evitar_: upkeep, consumo, salário

**Fome**:
Estado de uma unidade cuja manutenção não foi paga; dura a rodada seguinte e reduz sua eficácia, sem matá-la.
_Evitar_: inanição, debuff de comida

**Limite de população**:
O número máximo de unidades vivas ao mesmo tempo, dado pelo castelo e aumentado por casas.
_Evitar_: supply, cap, capacidade

**Construção**:
Estrutura do jogador posicionada no mapa (castelo, casa, quartel, arquearia, monastério ou torre); bloqueia a passagem de unidades.
_Evitar_: prédio, edifício, estrutura

**Fundação**:
Uma construção posicionada e paga que ainda não foi concluída pelos peões.
_Evitar_: obra, canteiro, construção em andamento

## Unidades

**Unidade**:
Qualquer personagem controlável do jogador: peão ou tropa.
_Evitar_: personagem, boneco

**Peão**:
Unidade que coleta recursos e constrói.
_Evitar_: trabalhador, aldeão, pawn

**Tropa**:
Unidade de combate: guerreiro, arqueiro, lanceiro ou monge.
_Evitar_: soldado, exército

**Posto**:
O ponto que uma tropa guarda quando não tem ordem; ela volta para ele depois de lutar.
_Evitar_: posição de guarda, home

**Raio de detecção**:
A distância em que uma unidade percebe inimigos e passa a reagir a eles.
_Evitar_: aggro, campo de visão, alcance de visão

**Coleira**:
A distância máxima que uma tropa se afasta do seu posto perseguindo um inimigo antes de desistir e voltar.
_Evitar_: leash, raio de perseguição

## Cartas

**Carta**:
Uma recompensa escolhida na Escolha de carta; pode ser Melhoria, Desbloqueio, Poder ou Dádiva.
_Evitar_: card, upgrade, perk

**Oferta**:
As três cartas diferentes apresentadas numa Escolha de carta.
_Evitar_: mão, loja, opções

**Melhoria**:
Carta de efeito passivo e permanente (ex.: tropas de um tipo causam mais dano).
_Evitar_: buff, passiva

**Desbloqueio**:
Carta que libera uma construção ou tipo de tropa antes indisponível na run.
_Evitar_: unlock, tecnologia

**Poder**:
Carta que concede uma habilidade ativa, acionada pelo jogador, com usos que recarregam a cada rodada.
_Evitar_: magia, feitiço, skill

**Dádiva**:
Carta de efeito único aplicado no momento da escolha (ex.: curar o castelo, ganhar recursos).
_Evitar_: bônus, presente, recompensa instantânea
