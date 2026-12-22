# Protótipo das Plantas

Type: prototype
Status: resolved
Blocked by: —

## Question

Formar desenhos no Tabuleiro é uma decisão boa de tomar, ou só atrapalha as Áreas de influência?

Um Tabuleiro interativo e descartável, de 3×3 a 5×5, em que dá para pôr construções e Melhorias, ver as Plantas reconhecidas (Fileira, Praça e Guarnição) e os bônus delas junto dos bônus das Melhorias.

O que observar: se as Plantas aparecem sozinhas ou pedem plano, se cabem no 3×3 inicial, se existe um Tabuleiro melhor sempre igual, e como mostrar o desenho reconhecido sem poluir.

## Protótipo

[Protótipo das Plantas](https://claude.ai/artifact/MGcyGQB63biXHyC6szDRBk), com cópia em [`prototipos/plantas.html`](../prototipos/plantas.html). A regra está isolada em `prototipos/plantas-logica.js`, e as medições, em `prototipos/medicao/`.

O que a simulação mediu, numa conta simplificada (raiz de dano por segundo × vida, sem inimigos, Decretos nem ouro):

- Sem mirar em Plantas, 57% das runs chegam ao dia 15 com alguma; mirando, 86%. No dia 5, 24% e 57%. A Praça é a mais comum, e a Guarnição, a mais rara (5% e 10%).
- Com as mesmas peças, arrumar pensando nas Plantas rende de 2% (3×3) a 5% (5×5) de força. Com Fileira e Praça em 40%, de 5% a 11%.
- Com peças livres, o melhor Tabuleiro é quase só de Quartéis, em todos os tamanhos, porque cada Quartel do meio fecha uma Guarnição. Pedindo o centro diferente dos quatro, o Tabuleiro só de Quartéis deixa de ser o melhor, mas o Quartel continua a maioria (8 de 9 no 3×3), como já era sem Plantas. No 5×5 a busca é fraca, e o resultado é só indicativo.

## Answer

Formar desenhos é uma boa decisão: as Plantas ficam, com ajustes.

- **Cabem no 3×3** e disputam o Lote com as Melhorias sem anular nenhuma das duas.
- **Guarnição**: o centro tem de ser diferente dos quatro em volta.
- **Bônus**: Fileira e Praça sobem de 20% para 40%. Com 20%, planejar quase não rende.
- **Fileira** só na horizontal.
- **Como mostrar**: contorno ao formar a Planta e ao passar o mouse ou tocar; no resto do tempo, só a marca de cor no canto do Lote.

O catálogo, a soma de Plantas iguais e a Dádiva ficam para as [Regras das Plantas do reino](12-regras-das-plantas-do-reino.md).
