# 09: Ciclo da rodada

Spec: [MVP jogável](../spec.md)

**What to build:** A run passa a ter rodadas: Preparação com cronômetro (90 s na primeira, 60 s nas demais), Cerco e fim da rodada. O botão "Começar já" encerra a Preparação e dá ouro proporcional ao tempo restante. Por enquanto a onda é simples (alguns guerreiros vermelhos num ponto fixo, crescendo por rodada). O Cerco termina quando todos os inimigos morrem ou quando o castelo perde 25% da vida máxima na rodada (os restantes fogem). Castelo a zero é derrota imediata. No início de cada Preparação: renda fixa de ouro e cura total das unidades. Esc pausa: a câmera se move, mas ordens não são aceitas. HUD: medalhão com rodada, cronômetro e "Começar já"; faixa do Cerco; espada com a vida do castelo e a marca do teto de 25%.

**Blocked by:** 08

**Status:** done

- [x] Teste de simulação: o Cerco começa quando o cronômetro zera e a duração respeita 90 s e 60 s.
- [x] Teste de simulação: "Começar já" inicia o Cerco e paga o bônus esperado.
- [x] Teste de simulação: o Cerco termina quando a onda morre e a próxima Preparação começa com renda e cura.
- [x] Teste de simulação: ao perder 25% da vida máxima na rodada, os inimigos fogem e o Cerco termina.
- [x] Teste de simulação: castelo a zero leva ao estado de derrota.
- [x] Teste de simulação: com o jogo pausado, ordens são ignoradas.
- [x] Testes unitários: bônus por adiantar e teto de dano.
- [x] No jogo, o HUD mostra medalhão, cronômetro, botão e espada do castelo.
