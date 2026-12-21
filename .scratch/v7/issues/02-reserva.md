# 02: Reserva

**What to build:** um espaço fora da Mão que guarda 1 carta para as rodadas seguintes.
- Com uma carta da Mão selecionada, clicar no espaço da Reserva, à esquerda da Mão, guarda a carta. Guardar é grátis. A Mão continua por clique, como hoje; não há arraste.
- Com a Reserva cheia, as duas cartas trocam de lugar: a antiga volta para a Mão.
- A carta da Reserva fica lá até ser jogada ou trocada. Começar a Batalha e trocar a Mão não mexem nela.
- Ela é jogada em qualquer Planejamento como uma carta da Mão, com as mesmas validações e o mesmo preço, pago ao jogar.
- Qualquer carta pode ser guardada, inclusive a Lendária. A Lendária na Reserva não é oferecida de novo.
- Uma carta da Reserva sem jogada válida continua lá, apagada.
- A Reserva começa vazia em toda run.

**Blocked by:** 01 (Bot de balanceamento)

**Status:** done

- [x] Estado da Reserva (0 ou 1 carta), zerado no início da run e intocado pelo descarte da Mão e pela troca de Mão
- [x] Guardar e trocar de lugar em função pura testada
- [x] Jogar a carta da Reserva pelo mesmo caminho de validação e preço da Mão
- [x] Lendária na Reserva conta como oferecida e não volta à Mão enquanto estiver lá (a oferta hoje só exclui Fusões já no Tabuleiro)
- [x] Testes no `Sim`: a carta guardada está na Reserva no Planejamento seguinte; trocar a Mão não a muda; guardar com a Reserva cheia troca as duas; jogar da Reserva cobra o preço e esvazia a Reserva; sem ouro, a jogada é recusada e a carta continua lá
- [x] Teste no `Sim`: a Lendária guardada pode ser jogada rodadas depois e não aparece duplicada na Mão
- [x] View: espaço da Reserva à esquerda da Mão; clicar nele com uma carta da Mão selecionada guarda; clicar na carta da Reserva a seleciona para jogar; carta apagada quando não há jogada válida
- [x] Políticas gulosa e poupadora do bot guardam a carta mais cara que não coube no ouro; teste puro
- [x] Demo `reserve`; `CLAUDE.md` e GDD (Planejamento e Cartas) atualizados

## Notas da implementação

- Arquivo novo `src/cards/reserve.rs`: recurso `Reserve(pub Option<CardId>)`, função pura `stash(&mut Hand, &mut Reserve, slot) -> bool`, `CardSource::{Hand(usize), Reserve}` e o `ReservePlugin` (registrado no `CardsPlugin`).
- Mensagens novas: `StashCard { slot_in_hand }` (guarda ou troca), `PlayReserved { lot }` e `ReplacePowerWithReserved { discard }`. `PlayCard` e `ReplacePower` não mudaram; as irmãs reutilizam `Kingdoms::play` (`cards/hand.rs`, valida e aplica) e `replace_power` (`cards/powers.rs`), então preço e validação são os mesmos da Mão. As três só são lidas no Planejamento, depois de `reroll_hand`.
- Guardar um espaço vazio ou inexistente da Mão não faz nada: a carta da Reserva só sai jogada ou trocada. Na troca, a carta antiga volta para o mesmo espaço da Mão.
- `discard_hand` e `reroll_hand` não tocam em `Reserve`; `reset_run_resources` a zera.
- Lendária: `Dealer::offer_legendary` exclui a Fusão cuja carta está na Reserva. Se a Lendária voltar para a Mão numa troca de lugar, vale a regra antiga (sobrevive à troca de Mão, some na Batalha e pode voltar).
- View (`ui/hand_view.rs`): `HandSelection` e `DiscardChoice` passaram a guardar `Option<CardSource>`. `HandButton::Reserve` é o quadro "Reserva", primeiro filho da fileira de cartas. `card_click(clicked, card, selection)` é a regra pura do clique e ganhou `CardClick::Stash(slot)` no lugar de `Refuse`.
- Decisões que o ticket não cobria:
  - carta que não pode ser jogada (sem ouro, por exemplo) agora é selecionada no clique, em vez de recusada, senão não haveria como guardá-la;
  - carta que não pede Lote é jogada no primeiro clique na Mão, então para guardá-la o caminho é o inverso: clicar na Reserva (que fica selecionada, mesmo vazia) e depois na carta;
  - a carta da Reserva é sempre selecionada no primeiro clique; com ela selecionada, um Lote válido a joga, e um segundo clique joga a que não pede Lote (ou abre o descarte do 5º Poder).
- A carta que volta da Reserva para a Mão não reabre a revelação: `track_reveal` chama `HandReveal::follow` quando a Reserva mudou no mesmo quadro.
- Bot: `PlanningView.reserve`; `Move::Stash { slot }`, `Move::PlayReserved { lot }`, `Move::ReplacePowerWithReserved { discard }`. A gulosa e a poupadora consideram a carta da Reserva junto das da Mão; quando nada cabe, `stash_move` guarda a carta mais cara da Mão com preço acima do orçamento, só se a Reserva estiver vazia ou tiver uma carta mais barata. Como cada troca sobe o preço guardado, a repetição termina sozinha. A aleatória não usa a Reserva. `played` do relatório conta a carta quando a Reserva esvazia.
- `.scratch/v7/baseline.txt` não foi regenerada; as runs da gulosa e da poupadora mudam com a Reserva.
- Demo `reserve`: Mão com Arquearia, Torre (selecionada) e Baú de ouro, e uma Forja na Reserva.
