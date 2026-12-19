# Combate e IA das unidades

Type: prototype
Status: resolved
Blocked by: 04

## Question

Como as unidades (aliadas e inimigas) escolhem alvos e se movem no Cerco: raio de detecção, prioridade de alvo (tropa, construção, castelo), comportamento ao receber ordem do jogador, como ordens interagem com a IA automática, como unidades contornam construções (que bloqueiam a passagem) e quando inimigos sem caminho livre atacam a construção no caminho? Validar com um protótipo jogável de uma luta pequena.

## Answer

Validado com um protótipo jogável (simulação em HTML com regras alternáveis e 6 cenários guiados). Protótipo guardado na branch descartável `prototype/combate-e-ia`, arquivo `prototypes/combate-e-ia.prototype.html` (abre com dois cliques).

**Tropas aliadas**
- Cada tropa tem um Posto (onde foi deixada ou para onde foi mandada).
- Raio de detecção de ~5 tiles (arqueiros: o maior entre isso e o próprio alcance). Atacam o inimigo mais próximo dentro do raio.
- Revidam quem as atacar de fora do raio, desde que o atacante esteja dentro da Coleira.
- Coleira de ~6 tiles: ao passar disso, largam o alvo e voltam ao posto ignorando inimigos até chegar.
- Monge cura o aliado ferido mais próximo dentro do raio; sem feridos, volta ao posto.

**Ordens**
- Clique direito: mover ignorando inimigos (recuar, reposicionar). Ao chegar, o destino vira o novo posto.
- Tecla A + clique direito: mover atacando quem aparecer no caminho.
- Ordem tem prioridade sobre a IA até ser concluída.

**Inimigos**
- Marcham até o castelo pelo menor caminho, contornando construções.
- Prioridade de alvo: unidades dentro do raio primeiro; depois torres dentro do raio; demais construções só quando bloqueiam o caminho. Revidam quem os atacar.
- Sem caminho livre até o castelo (muralha completa), escolhem a construção que bloqueia o caminho de menor custo, derrubam e seguem pela brecha.

**Peões**
- Fogem para o castelo quando um inimigo chega a ~4 tiles e ficam abrigados até a onda inteira morrer; depois voltam ao trabalho sozinhos. Peões longe da onda continuam trabalhando.
- Achado do protótipo: a regra "sai quando não há inimigos por perto" fazia peões voltarem cedo e morrerem na onda.

**Movimento**
- Unidades colidem entre si (se empurram, não se sobrepõem); construções bloqueiam a passagem. Pathfinding em grade com 8 direções, sem cortar cantos de construções.
- Torres atacam o inimigo mais próximo dentro do alcance.

**Achados do protótipo**
- Com inimigos atacando "o alvo mais próximo", paredes de casas viravam isca e absorviam a onda inteira; com a regra escolhida, paredes funcionam como obstáculo e torres viram alvo prioritário.
- Recuar com "mover ignorando inimigos" funciona, mas tropas recuando apanham pelas costas: é uma escolha com custo, como deve ser.

**Fica para o balanceamento**: raio de detecção, coleira e raio de fuga exatos; os números de vida/dano usados no protótipo são só ilustrativos.

**Efeitos em outros tickets**: Ondas e inimigos desbloqueado, já com a prioridade de alvo dos inimigos decidida. Fog de colisão resolvido.
