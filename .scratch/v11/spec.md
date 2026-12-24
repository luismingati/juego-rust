# Spec v11: Poderes que escalam

**Status:** ready-for-agent (números a confirmar na medição)

## Problem Statement

- **O efeito dos Poderes é fixo, e a vida da Onda cresce sem parar.** No dia 34, um guerreiro inimigo comum tem cerca de 141 mil de vida, e a Chuva de flechas causa 40. Vinte usos no mesmo inimigo tiram menos de 1% da vida dele.
- **A Cura divina perde valor com os níveis.** Cura 60: 38% da vida de um guerreiro de nível 3 e 3% de um de nível 14, sem contar Melhorias.
- **Só o Grito de guerra se mantém**, porque é em porcentagem.
- **Repetir a carta só dá mais usos.** Com 20 Flechas, o jogador clica 20 vezes por Batalha sem mudar a luta, e comprar a 21ª não muda nada.

## Solution

1. A força dos Poderes acompanha o exército do jogador.
2. Repetir um Poder dá usos até a 5ª cópia e força da 6ª em diante, com um efeito novo nas cópias 5, 10 e 20.

## User Stories

1. Como jogador no fim do Reinado, quero que a Chuva de flechas fira de verdade, para valer o espaço de Poder.
2. Como jogador, quero que a Cura divina recupere uma parte da vida da tropa, para servir em qualquer dia.
3. Como jogador, quero que cada cópia de um Poder melhore algo, para nenhuma compra ser inútil.
4. Como jogador, quero marcos nas cópias 5, 10 e 20, para ter o que buscar.
5. Como jogador, quero no máximo poucos cliques por Poder na Batalha.
6. Como jogador, quero ver na carta quantas cópias tenho e o que o próximo marco dá, antes de comprar.
7. Como jogador no começo da run, quero que os Poderes continuem tão úteis quanto hoje.

## Implementation Decisions

### Força

- **Golpe de referência**: o dano do Esquadrão ou da Torre mais forte do Tabuleiro, medido no Grito, com nível de luta, bônus somados, multiplicadores e Força extra. Os fatores de cada tropa (Fúria, Pacto de sangue, Santuário) e o próprio Grito de guerra ficam de fora. Não muda se o Esquadrão cair.
- **Piso**: o dano nunca fica abaixo do valor de hoje, também sem nenhuma construção que ataque.

| Poder | Hoje | Novo, com 1 cópia |
|---|---|---|
| Chuva de flechas | 40 | 3,3× o golpe de referência |
| Incêndio | 15 por segundo, 5 s | 1,25× por segundo, 5 s |
| Explosão | 150 | 12,5× |
| Cura divina | 60 | 50% da vida máxima da tropa |
| Grito de guerra | +30% de dano e velocidade, 10 s | Igual |
| Vendaval | Leva à entrada, menos o Chefe | Igual |

Os múltiplos saem do guerreiro de nível 1, que bate 12: com ele, os valores são os de hoje.

### Cópias

- O espaço de Poder passa a guardar o número de **cópias**, separado dos usos.
- **Usos**: um por cópia, até 5. Relicário, Pactos e Tempestade mexem nos usos como hoje, depois desse limite.
- **Força**: cada cópia a partir da 6ª soma 20% da força base, sem teto (ver ADR 0002). Dez cópias dão ×2; vinte dão ×4.
  - No Grito, só o dano cresce; a velocidade fica em +30%.
- **Gêmea**: o Poder com esse Selo conta o dobro de cópias. Deixa de dobrar os usos por fora do limite.
- **Descartar** o Poder perde as cópias, como hoje perde os usos.

### Marcos

Cada marco soma aos anteriores.

| Poder | 5 cópias | 10 cópias | 20 cópias |
|---|---|---|---|
| Chuva de flechas | Área 50% maior | Deixa em chamas quem atinge | Uma segunda chuva cai 1 s depois, no mesmo lugar |
| Grito de guerra | Dura 15 s | O primeiro da Batalha sai sozinho no Grito e não gasta uso | Também dá +30% de cadência |
| Cura divina | O que sobra vira Escudo, mesmo sem a Égide | Alcança o campo todo e não pede alvo | Traz de volta quem caiu, com metade da vida |
| Incêndio | Dura 10 s | Quem morre no fogo o espalha por 3 s ao redor | Causa o dobro de dano no Chefe |
| Explosão | Atordoa por 1,5 s | Raio dobrado | Quem morre nela explode também |
| Vendaval | Fere como uma Chuva de flechas de 1 cópia, vezes a força das cópias do Vendaval | Atordoa por 2 s na entrada | Leva também o Chefe |

- **Escudo da Cura**: até metade da vida máxima, somado ao limite de cada Égide.
- **Volta da Cura**: cada tropa volta no máximo uma vez por Batalha por este marco, no lugar em que caiu e dentro do teto. Soma com Cemitério, Legião e Segunda vida.
- **Explosão em cadeia e fogo espalhado** usam a fila de reações e respeitam o teto dela por quadro. A explosão de quem morre causa metade do dano e pode continuar a cadeia.
- **Chefe**: continua imune a atordoamento.

### Regras que cruzam

- **Silêncio** cala também o Grito automático.
- **Jejum, Exaustão e Onda Profana** valem para a Cura divina inteira: com a cura parada, ninguém volta; na Profana, a cura e o Escudo valem metade.
- **Peso do ouro** limita o dano dos Poderes, como hoje.
- **Tambores de guerra**: o Grito automático e o usado continuam sem somar nas tropas que já lutam sob eles.
- **Fornalha, Brasa, Estopim e Inferno** leem as chamas da Chuva de flechas como as do Incêndio. As flechas do Poder não contam para o acúmulo do Inferno.
- **Fusões**: Poder como Ingrediente não muda.

### Casos de borda

Fechados pelo coordenador depois de mapear o código. Valem sobre o texto dos tickets.

- **Golpe de referência**: o maior dano por golpe que a Ficha mostra entre as construções que lutam no dia, medido no Grito. Construção apagada por Embargo e Mercenários ficam de fora.
- **"O mesmo de hoje"** vale para o Quartel de nível 1. Uma tropa que bate mais forte, como a Lançaria, já dá mais desde o dia 1.
- **Piso da Cura**: nunca menos que 60, antes da força das cópias.
- **Gêmea** não dobra mais o uso extra do Relicário.
- **Chamas da Chuva de flechas**: a marca de chamas de sempre (4 s) e, enquanto ela durar, o dano por segundo do Incêndio de 1 cópia. Chamas novas renovam o tempo e não somam dano.
- **Fogo espalhado**: 3 s, com metade do raio e o mesmo dano por segundo do Incêndio que o criou. Não se espalha de novo, e vários fogos espalhados não somam dano no mesmo inimigo.
- **Fogos espalhados colados**: quem morre bem perto do centro de um fogo espalhado renova o tempo dele em vez de abrir outro. Segura o número de fogos numa horda.
- **Peso do ouro e Incêndio**: o fogo fere em golpes de 0,5 s, e o limite vale para cada golpe. Antes, com golpes contínuos, o limite quase nunca o alcançava.
- **Onda Profana e Escudo da Cura**: a cura recebida e o limite do Escudo deste marco caem pela metade.
- **Cadeia da Explosão**: cada explosão usa o raio original, sem dobrar, e não atordoa. Vale como dano de Poder, então respeita o Peso do ouro.
- **Fim da Batalha**: segunda chuva, fogo e cadeia pendentes somem.
- **Tambores de guerra e Grito**: em cada bônus (dano, velocidade, cadência) vale o maior dos dois, sem somar.
- **Volta da Cura**: só tropas de Esquadrão mortas na luta, com os atributos que tinham e metade da vida. Quem saiu pela Moenda ou trocou de lado (Vira-casacas) não volta. Isso vale também para o sacrificado que o Último fôlego segurou de pé. O que a tropa já gastou na Batalha, como os abates do Cabeça a prêmio, continua gasto.

### Interface

- **Na carta da Mão**: "Você tem 7 · com esta, +20% de força" ou, quando a compra alcança um marco, o texto do marco em destaque.
- **No painel de Poderes**: o número de cópias, a força atual e, ao passar o mouse, os três marcos, com os alcançados acesos.
- O marco alcançado usa a mesma festa do Ápice.

### Bot, capturas e documentação

- Hoje o bot gasta todos os usos no Grito, quando ninguém está ferido, então a Cura divina fica quase sem medida. Passa a guardá-la para quando metade das tropas estiver ferida.
- O relatório ganha as cópias por Poder no fim da run e a vitória das runs que chegaram a cada marco.
- Demo nova: `power-marks`, com o painel e uma carta prestes a alcançar um marco.
- GDD e glossário recebem as regras em definitivo; "marco" entra no glossário.

## Testing Decisions

- **Um bom teste** verifica o que se vê no jogo ou o resultado de uma regra pura.
- **Funções puras**: usos e força por número de cópias, marcos alcançados, golpe de referência e piso.
- **Cenários no `Sim`**:
  - com um Quartel de nível 1, cada Poder causa o mesmo de hoje;
  - o dano cresce com o nível da construção mais forte;
  - a 6ª cópia não dá uso e soma 20% de força;
  - Gêmea conta em dobro, também quando o Selo passa para um Poder que já estava no espaço;
  - um cenário por marco, com 1 cópia a menos e com a cópia do marco;
  - Silêncio impede o Grito automático; Jejum impede a volta das tropas;
  - a cadeia da Explosão respeita o teto por quadro.
- **Prior art**: os testes de Poderes, Selos, Mesma lâmina, Cemitério, Morte explosiva e Embargos.

## Medição

- Base nova com o bot atual antes de mudar números, depois a tabela "Dificuldade" do GDD, com 1.000 runs por política.
- **Faixas**: as mesmas da v10. Nenhum Poder sozinho pode mudar a vitória da gulosa em mais de 15 pontos.
- **Reinado**: no máximo 10% das runs que venceram passam da rodada 50.
- **Alvo no dia 34**, com um golpe mais forte de 1.014 (mediana de 135 runs da gulosa; na poupadora, 731 em 140 runs): 20 Flechas causam 1.014 × 3,3 × 4, perto de 13 mil por chuva. São 5 usos de 2 chuvas, uns 134 mil, contra os 800 de hoje e os 141 mil de vida de um guerreiro. Fere a área inteira sem decidir a luta sozinha.

## Out of Scope

- Marcos para Decretos repetidos.
- Comprar cartas ou níveis em lote.
- Poderes novos e mudança de preço dos Poderes.

## Further Notes

- **Ordem sugerida**: cópias, usos e força; golpe de referência e Cura em porcentagem; marcos de cada Poder; interface; bot e medição.
- **Muda para quem já joga assim**: 20 Flechas Gêmeas dão hoje 20 usos. Passam a dar 5, com ×4 de força e os três marcos.
- **Aprovado pelo jogador**: os marcos do Vendaval, a velocidade fixa do Grito e a volta de cada tropa no máximo uma vez por Batalha.
- **Decisões tomadas nesta spec, sem conversa com o jogador**: a seção "Casos de borda", o piso e a metade do dano na cadeia da Explosão.
