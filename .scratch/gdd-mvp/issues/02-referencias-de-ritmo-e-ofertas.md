# Referências: ritmo de ondas e ofertas de cartas no gênero

Type: research
Status: resolved

## Question

Como jogos de defesa por rodadas e roguelikes de escolha de recompensa (ex.: Thronefall, Kingdom Two Crowns, They Are Billions, 9 Kings, Slay the Spire, Vampire Survivors) estruturam (a) a curva de dificuldade das ondas ao longo de ~15 rodadas, (b) a duração da fase de preparação versus a de combate, e (c) as regras de oferta de recompensas (raridade, garantia de variedade, sinergias, evitar ofertas inúteis)? O objetivo são padrões gerais e números de referência para embasar os tickets de economia, ondas e cartas, não copiar o design de um jogo específico.

## Answer

Achados completos, com fontes e separação entre fato e síntese: [research/02-referencias-de-ritmo-e-ofertas.md](../research/02-referencias-de-ritmo-e-ofertas.md).

- Curva de dificuldade: nenhum dos jogos analisados usa exponencial pura na run inteira. O padrão é crescimento exponencial no começo e depois linear, com picos de elite/horda pré-anunciados e uma rodada de respiro antes do chefe. No início a dificuldade vem da quantidade e dos tipos novos de inimigo, mais que da força individual.
- Duração das fases: no gênero, a fase de construção geralmente não tem cronômetro; o nosso cronômetro de Preparação é uma escolha incomum. O combate cresce de ~20–25 s até ~60 s, e o chefe dura ~90 s.
- Ofertas: 3 opções sem repetição, raridade por pesos com contador de "azar" que aumenta a chance de raras, filtro que remove ofertas inúteis, pesos maiores para sinergias com o que o jogador já tem, e reroll pago com custo crescente.
- Números de partida sugeridos (síntese, não fato): Preparação de 50–60 s com botão que adianta o Cerco pagando ouro pelo tempo restante; orçamento de onda 10 pontos ×1,30 por rodada até a 7ª e depois +8 por rodada; elites nas rodadas 5 e 10, respiros nas 6 e 11; cartas 65/30/5 de raridade.
- Lacunas: sem números primários para Kingdom Two Crowns, They Are Billions e Hades.
