# GDD

Documento de design do jogo. Os termos seguem o [`GLOSSARY.md`](../GLOSSARY.md). Aqui ficam a intenção e as regras. Números (custos, vida, dano, tempos, orçamentos) ficam no `Balance` do código, e o catálogo completo de cartas fica em `src/cards/`.

## 1. Visão

RTS 2D medieval em que o jogador defende o castelo contra ondas de inimigos ao longo de 15 rodadas. Cada rodada tem três momentos:

- o jogador coleta, constrói e treina tropas em tempo real;
- a onda ataca;
- o jogador escolhe uma carta que muda as regras a seu favor, como num roguelike.

- Desktop, mouse e teclado. Rust + Bevy, assets Tiny Swords (Free Pack).
- Run de 20–30 min. **Vitória**: derrotar o chefe da rodada 15. **Derrota**: o castelo chega a zero.

## 2. Estrutura da run

```
Run = 15 × Rodada
Rodada = Preparação → Cerco → Fim da rodada (Manutenção → Resumo → Escolha de carta)
```

- A base é persistente: construções, tropas e recursos passam de uma rodada para a outra. Perdas são permanentes.
- O mapa é fixo e desenhado à mão.
- Início: castelo, 3 peões, 2 guerreiros e recursos para a primeira casa ou tropa.
- Os recursos ficam perto do castelo: ouro a sudeste e bosque ao norte. Há reservas menores mais longe, no lado de onde vêm os inimigos.

**Preparação**
- Tem cronômetro, mais longo na primeira rodada.
- "Começar já" encerra antes e paga ouro pelo tempo restante.
- Ao começar, o jogador recebe a renda fixa, as unidades sem Fome são curadas e os Poderes recarregam.
- Construções não se recuperam sozinhas.
- A prévia da próxima onda fica sempre visível: facção, tipos, quantidades e pontos de entrada. Elite e chefe aparecem em destaque.

**Cerco**
- A economia continua.
- O Cerco termina quando a onda inteira morre.
- **Teto de dano**: se o castelo perder 25% da vida máxima na rodada, os inimigos restantes fogem.
- Castelo em zero significa derrota imediata.

**Fim da rodada** (jogo pausado)
1. Manutenção: cada unidade come 1 de carne. Quem não come entra em Fome na rodada seguinte.
2. Resumo da rodada.
3. Escolha de carta.

Matar o chefe dá vitória imediata, sem manutenção nem carta.

**Pausa**: Esc pausa a qualquer momento. Pausado, a câmera se move, mas não dá para dar ordens. Não há controle de velocidade.

## 3. Economia

| Recurso | Uso | Fontes |
|---|---|---|
| Madeira | Construir e reparar | Árvores (viram toco e voltam a crescer depois de algumas rodadas) |
| Ouro | Treinar, trocar oferta de cartas | Pedras de ouro (esgotam de vez), renda fixa, abates, "Começar já" |
| Carne | Manutenção | Ovelhas (renascem no pasto entre rodadas, até um limite) |

- O peão vai à fonte, trabalha e leva uma carga até o castelo, que é o único ponto de entrega.
- Quando a fonte acaba, o peão procura sozinho a fonte mais próxima do mesmo tipo.
- Peão sem ordem fica parado. O selo "N peões parados" avisa.
- **Fome**: dura a rodada seguinte e tira 25% do dano e a cura da Preparação. Ninguém morre de fome. Os peões comem primeiro, depois as tropas mais antigas.
- **População**: base do castelo mais um bônus por casa. Se uma casa cair, ninguém morre, só não dá para treinar.

## 4. Unidades

| Unidade | Papel | Treinada em | Disponível |
|---|---|---|---|
| Peão | Coleta, constrói e repara; não luta | Castelo | Inicial |
| Guerreiro | Linha de frente; muita vida | Quartel | Inicial |
| Lanceiro | Alcance curto maior, dano alto, golpe em linha | Quartel | Carta |
| Arqueiro | Longo alcance, pouca vida, flecha teleguiada | Arquearia | Carta |
| Monge | Cura o aliado ferido mais próximo; não ataca | Monastério | Carta |

- **Atributos**: vida, dano, alcance, cadência e velocidade. Não há armadura, crítico, níveis nem vantagem entre tipos.
- Custo só em ouro, pago ao enfileirar e devolvido ao cancelar.
- Cartas afetam todas as unidades do tipo, inclusive as que já existem.
- **Limites dos assets**:
  - nenhuma unidade tem animação de morte nem de dano recebido;
  - o monge não tem animação de ataque;
  - o peão só tem animações de ferramenta.

## 5. Construções

| Construção | Função | Disponível |
|---|---|---|
| Castelo | Treina peões, ponto de entrega; sua vida é a vida da run | Já presente; não pode ser construído nem reparado |
| Casa | Aumenta a população | Inicial |
| Quartel | Treina guerreiros e lanceiros | Inicial |
| Torre | Atira sozinha no inimigo mais próximo | Inicial |
| Arquearia | Treina arqueiros | Carta |
| Monastério | Treina monges | Carta |

- Custo só em madeira, pago ao posicionar e devolvido ao cancelar.
- Posicionamento livre na grade, em qualquer grama, sem sobrepor nada.
- A obra nasce como **Fundação** e é erguida por peões. Mais peões aceleram a obra.
- Quem constrói a Fundação:
  1. os peões selecionados;
  2. sem seleção, o peão parado mais próximo;
  3. sem peão parado, a Fundação espera.
- Construções bloqueiam a passagem e servem para fazer funis. Cercar o castelo é permitido.
- Construção destruída some.
- Peões reparam gastando madeira.
- Demolir devolve metade da madeira.
- Construções de treino têm ponto de encontro.

## 6. Combate e IA

**Tropas aliadas**
- Cada tropa tem um **Posto**: o lugar onde foi deixada ou para onde foi mandada.
- A tropa ataca o inimigo mais próximo dentro do raio de detecção.
- Revida quem a atacar, desde que o atacante esteja dentro da **Coleira**.
- Se passar da Coleira, a tropa volta ao Posto.
- O monge cura e, sem feridos, volta ao Posto. Torres atacam o inimigo mais próximo.

**Ordens**

| Entrada | Efeito |
|---|---|
| Clique direito no chão | Move ignorando inimigos; o destino vira o Posto |
| Clique direito num inimigo | Persegue e ataca aquele alvo; ao matá-lo, luta com quem estiver perto |
| A + clique direito | Move atacando quem aparecer |
| Clique direito numa fonte (peão) | Coleta |
| X / H | Parar / Segurar posto |

Uma ordem tem prioridade sobre a IA até ser concluída.

**Inimigos**
- Marcham até o castelo pelo menor caminho.
- Atacam primeiro unidades, depois torres, e outras construções só quando bloqueiam o caminho.
- Se não houver caminho livre, derrubam a construção mais barata de atravessar.
- O chefe derruba qualquer construção no caminho.

**Peões**: fogem para o castelo ou para uma casa quando um inimigo se aproxima. Voltam ao trabalho quando a onda acaba.

**Movimento**: as unidades colidem entre si. O pathfinding é em grade, com 8 direções e sem cortar cantos.

## 7. Ondas

- Cada inimigo vale pontos, e cada rodada tem um orçamento de pontos que cresce ao longo da run.
- Rodadas de elite (5 e 10) vêm mais fortes, e as rodadas seguintes (6 e 11) são de respiro.
- A vida dos inimigos cresce por rodada.
- Há um teto de inimigos vivos ao mesmo tempo.

| Facção | Composição |
|---|---|
| Vermelha | Equilibrada: guerreiros e alguns arqueiros |
| Amarela | Muitos arqueiros |
| Roxa | Lanceiros com monges |
| Preta | Elites e chefe |

- Novos tipos de inimigo entram aos poucos: arqueiro a partir da rodada 3, lanceiro a partir da 5 e monge a partir da 8.
- Os pontos de entrada ficam na beira leste da ilha: 1 no início, 2 a partir da rodada 6 e 3 a partir da 11. A onda entra em grupos espaçados.
- **Elite**: unidade preta com muito mais vida e dano.
- **Chefe** (rodada 15): lanceiro preto gigante, com escolta grande. É anunciado a partir da rodada 13.
- Cada abate paga ouro proporcional aos pontos do inimigo.

## 8. Cartas

| Tipo | Comportamento | Cor |
|---|---|---|
| Melhoria | Passiva e permanente; acumula até um máximo | Azul |
| Desbloqueio | Libera unidade ou construção; sai da oferta depois de obtido | Amarelo |
| Poder | Habilidade ativa com usos por rodada; no máximo 4 (o 5º exige descartar um) | Vermelho |
| Dádiva | Efeito único imediato; é também a carta reserva | Roxo |

**Oferta**
- A oferta tem 3 cartas diferentes. O jogador escolhe 1, troca a oferta (a primeira troca da run é grátis, depois o preço sobe) ou pula (ganha um pouco de ouro).
- A raridade é sorteada por posição. Depois de uma rodada de elite, as chances melhoram. Um contador de azar escondido garante raras de tempos em tempos.
- Nas rodadas 1–3, a oferta tem uma carta de cada: Melhoria, Desbloqueio e Poder. Depois, no máximo 2 cartas do mesmo tipo.
- Nunca aparece carta inútil: algo que o jogador não pode ter, Desbloqueio repetido ou Melhoria já no máximo.
- Cartas ligadas ao que o jogador tem pesam mais no sorteio.

**Poderes**: são usados com as teclas 1–4 ou pelo botão e, se precisarem de alvo, com um clique no mapa. Recarregam a cada Preparação.

## 9. Interface

Usa os elementos de `UI Elements` do pacote em 9-slice: papel, madeira, fitas, botões e espadas.

- **Topo**:
  - faixa de recursos e população, selo de peões parados e engrenagem de pausa;
  - no centro, a fita da rodada (Preparação com cronômetro e "Começar já", ou Cerco com inimigos restantes) e a vida do castelo em forma de espada;
  - à direita, a prévia da onda.
- **Barra de comando**:
  - à esquerda, retrato e vida da seleção;
  - no centro, os botões de construir e treinar, com custo e cadeado de Desbloqueio;
  - à direita, os 4 Poderes.
- **Telas sobrepostas**: Resumo, Escolha de carta, Pausa (Continuar, Reiniciar, Sair) e Vitória/Derrota com as estatísticas da run.

## 10. Controles

| Entrada | Ação |
|---|---|
| WASD / setas / botão do meio | Câmera |
| Roda do mouse | Zoom |
| Clique esquerdo / arrastar | Selecionar (Shift adiciona) |
| Clique direito | Mover, atacar, coletar, ponto de encontro |
| A + clique direito | Mover atacando |
| 1–4 | Poderes (1–3 escolhem a carta na oferta) |
| `.` | Próximo peão parado |
| Esc | Pausa / cancelar |

## 11. Em aberto

- Balanceamento fino, depois de jogar.
- Feedback visual de dano e morte: números de dano, tremor de câmera, partículas.
- Indicador no mapa de onde o jogador clicou para mover ou atacar.
- Menu inicial e tutorial.
- Seleção de dificuldade.

## 12. Fora do escopo

- Outros reis.
- IA rival que coleta e constrói.
- Mapa procedural.
- Progressão entre runs.
- Som e música.
- Salvar no meio da run.
- Multiplayer.
- Controle de velocidade.
- Cartas que exigem assets inexistentes.
