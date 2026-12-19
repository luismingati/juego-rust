# 01: Revelação da Mão

**What to build:** a Mão passa a entrar com as cartas viradas, que desviram uma a uma. Isso acontece a cada nova Mão (início do Planejamento) e a cada troca de Mão. A carta Rara pulsa num brilho dourado que assenta. Uma carta ainda virada não aceita clique. A animação continua de onde estava quando a Mão é reconstruída por mudança de ouro, Tabuleiro ou seleção, e não recomeça. A revelação de uma Mão de 3 dura por volta de um segundo e meio e usa tempo real, sem ser afetada pela velocidade da Batalha. A pose da Lendária (desvirar por último, com tremor e pausa de suspense) já fica pronta na função pura, embora ainda não exista Lendária no jogo.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Função pura de pose: lado (verso/frente), escala do giro e intensidade do brilho por carta e instante, com começo escalonado por posição; testes em instantes-chave
- [x] A pose da Lendária desvira por último e tem pausa de suspense; testada na função
- [x] Função pura que detecta Mão nova (troca, nova rodada) e ignora carta jogada; testes
- [x] Instante de abertura guardado num recurso; cartas reconstruídas continuam a animação
- [x] Verso por cima da carta enquanto ela está virada; clique ignorado em carta virada
- [x] Pulso de brilho da Rara, que depois assenta no brilho normal de raridade
- [x] Demo `reveal` (Mão no meio da revelação, com uma Rara)
- [x] As demos `hand`, `upgrades` e `discard` capturam com a revelação terminada

**Notas da implementação:**
- Lógica pura em `ui/hand_reveal.rs`: `reveal_pose(flourishes, index, elapsed)` devolve `CardPose { side, flip, glow, tremor }`; `Flourish::{Plain, Golden, Legendary}` (Rara vira `Golden`; `Legendary` já tem a pose: desvira depois das outras, após 0,7 s de tremor crescente). Mão de 3 comum termina em 1,4 s; a Rara pulsa mais 0,7 s.
- `is_new_hand` compara com a Mão já mostrada: troca (contador `rerolls`) ou carta nova num espaço contam; jogar ou descartar não.
- Recurso `HandReveal` guarda a Mão mostrada e o instante de abertura em `Time<Real>`; `rebuild_hand` recria as cartas já na pose atual e `animate_reveal` atualiza `UiTransform` (giro em X e tremor), o verso (`CardBack`, madeira com escudo, cobrindo também a fita) e o `BoxShadow` (`lit_glow`).
- Clique em carta virada é ignorado em `press_hand_button` (`HandState::face_up`).
- Demos `hand`, `upgrades` e `discard` usam `HandReveal::settled`; a demo `reveal` fixa a revelação em 1,1 s.
