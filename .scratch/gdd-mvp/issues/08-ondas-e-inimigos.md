# Ondas e inimigos

Type: grilling
Status: resolved
Blocked by: 02, 04, 07

## Question

De onde vêm os inimigos (pontos de surgimento no mapa, que precisam aparecer na prévia da onda durante a Preparação), como a onda entra no mapa ao longo do Cerco (toda de uma vez ou em grupos), quais tipos aparecem em cada onda, como a força escala ao longo das ~15 rodadas, e como é o chefe da última rodada? (A prioridade de alvo dos inimigos já foi decidida em Combate e IA.)

## Answer

**Facções** (mesmos atributos por tipo; muda só a composição; a prévia mostra a facção)
- Vermelho: equilibrado, guerreiros com alguns arqueiros.
- Amarelo: muitos arqueiros; pune quem não tem linha de frente.
- Roxo: lanceiros com monges que curam os inimigos.
- Preto: elite e chefe; aparece nas rodadas de elite e na final.

**Tipos inimigos**: guerreiro (desde a rodada 1), arqueiro (a partir da 3), lanceiro (a partir da 5), monge (a partir da 8; cura inimigos). Sem peões inimigos.

**Entrada**
- 3 pontos de surgimento fixos na beira da ilha; inimigos saem da água com o efeito de respingo do pacote.
- Pontos usados por onda: 1 no início, 2 a partir da rodada 6, 3 a partir da 11. A prévia mostra quais.
- A onda entra em grupos espaçados por ~10 s.

**Curva de dificuldade** (formato decidido; números para o balanceamento)
- Cada inimigo vale pontos; cada rodada tem um orçamento. Referência: 10 pontos na rodada 1, ×1,30 por rodada até a 7ª, depois +8 por rodada.
- Rodadas 5 e 10: elite (+20% de orçamento, unidades pretas, anunciadas na prévia). Rodadas 6 e 11: respiro (−20%). Rodada 14: um pouco mais leve antes do chefe.
- Vida de cada inimigo +6% por rodada sobre a base.
- Teto de inimigos vivos ao mesmo tempo (referência: 80).

**Elite**: unidade preta com ~4× vida e ~2× dano; vale muito mais pontos.

**Chefe** (rodada 15): lanceiro preto em escala 1,6×, muita vida, golpe em linha devastador; derruba qualquer construção no caminho (ignora a regra de só atacar construções que bloqueiam); chega com uma escolta grande (~60% do orçamento da rodada 14); anunciado com destaque na prévia a partir da rodada 13.

**Ouro por abate**: proporcional aos pontos do inimigo.

**Limite de dano ao castelo**: no máximo 25% da vida máxima por rodada. Ao atingir o limite, os inimigos restantes fogem e o Cerco termina. Isso acrescenta uma exceção à regra de fim do Cerco decidida em [Ciclo da rodada](06-ciclo-da-rodada.md).

**Fica para o balanceamento**: pontos de cada tipo, orçamento exato por rodada, multiplicadores de elite e chefe, teto de inimigos, composição de cada facção.
