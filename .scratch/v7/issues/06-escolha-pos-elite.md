# 06: Escolha de Decreto pós-elite

**What to build:** vencer as rodadas 5 e 10 abre a escolha de 1 entre 3 Decretos, grátis.
- Os 3 Decretos são diferentes entre si e podem repetir um que o jogador já tem (Decretos acumulam).
- A escolha usa a tela de escolha genérica, com as opções desvirando como a Mão, e bloqueia o Planejamento seguinte até ser feita.
- O Decreto escolhido fica ativo na hora, sem cobrar ouro.
- A raridade melhorada da Mão depois da elite sai do jogo.

**Blocked by:** 01 (Bot de balanceamento)

**Status:** done

- [x] Sorteio de 3 Decretos diferentes em função pura testada; as opções não mudam se a tela for reaberta
- [x] Escolha pendente e resposta na lógica, visíveis ao `Sim` (hoje o estado da tela de escolha é só de view)
- [x] Tela de escolha atendendo três origens (Aprimoramento, Especialização e Decreto): uma não apaga a pendência da outra nem lê a resposta da outra; teste com uma construção chegando ao nível 3 enquanto a escolha de Decreto está pendente
- [x] Escolha pendente depois de vencer uma elite, bloqueando o Planejamento e a Batalha
- [x] Raridade melhorada pós-elite removida do sorteio da Mão e do `Balance`; testes dessa regra removidos
- [x] Testes no `Sim`: vencer a rodada 5 deixa a escolha pendente e a Batalha bloqueada; escolher ativa o Decreto sem mudar o ouro; escolher um Decreto que já está ativo acumula
- [x] Teste no `Sim`: uma rodada comum vencida não abre a escolha
- [x] Tela de escolha com os 3 Decretos e a revelação
- [x] O bot escolhe ao acaso
- [x] Demo `elite-choice`; `CLAUDE.md` e GDD (Estrutura da run) atualizados

## Notas da implementação

- Lógica em `src/cards/decree_choice.rs` (`DecreeChoicePlugin`, registrado no `CardsPlugin`): recurso `DecreeChoice { options: Option<[Decree; 3]> }` (`offering`, `pending`, `option`), mensagem `ChooseDecree { option }` e a função pura `decree_options(&mut GameRng) -> [Decree; DECREE_OPTIONS]`.
- O sorteio de Decreto tem um ponto único: `draw_decree(pool, &mut GameRng) -> Option<Decree>`, que sorteia com `weighted_index` e o peso de `decree_weight` (hoje 1.0 para todos). `decree_options` chama `draw_decree` 3 vezes tirando o sorteado do conjunto, e o Decreto de prêmio do ticket 05 (`draw_reward_decree`, em `rounds/enemy_choice.rs`) passou a chamar o mesmo `draw_decree`. O ticket 07 põe o peso de Arquétipo em `decree_weight` (e passa o `Kingdom` por `draw_decree`), valendo para os dois.
- `offer_decree_choice` roda em `OnEnter(RunPhase::Spoils)` e lê `BattleEnded`: `elite_won` exige `BattleOutcome::WaveDefeated` numa rodada `WaveKind::Elite`. Sobreviver à elite só com Vazamento não dá a escolha (o GDD chama de "vitória da rodada" só a Onda eliminada). O chefe não dá escolha.
- As opções ficam gravadas no recurso desde o Espólio, por isso reabrir a tela mostra as mesmas. `choose_decrees` (`GameSet::Orders`, só no Planejamento) chama `Decrees::enact` e limpa o recurso; opção fora do intervalo é ignorada. Não mexe no `Treasury`. `RunSetup` zera o recurso e o `Snapshot` do teste de reinício passou a incluí-lo.
- Bloqueio: `PendingDecision` ganhou `Decree` (dica "Escolha o Decreto antes de batalhar") e `pending_decision(&Board, &DecreeChoice)` / `battle_blocked(&Board, &DecreeChoice)` passaram a receber a escolha de Decreto. Ordem: Decreto, Aprimoramento, Especialização. Com a escolha de Decreto pendente a lógica recusa o Planejamento inteiro, não só a Batalha: `PlayCard`, `PlayReserved`, `StashCard`, `RerollHand`, `ReplacePower`, `ReplacePowerWithReserved` e `MoveConstruction` são lidos por `PlanningOrders<M>` (em `cards/decree_choice.rs`), que descarta os pedidos enquanto `DecreeChoice::pending()`; um pedido recusado não acontece depois da escolha. `ChooseDecree` só é aceito em `RunPhase::Planning` (no Espólio é descartado). Aprimoramento e Especialização continuam bloqueando só a Batalha e o mover, e podem ser respondidos com a escolha de Decreto pendente.
- Tela de escolha (`src/ui/choice_view.rs`): `PendingChoice` deixou de ser um `Option` único e virou um espaço por `ChoiceOrigin { Decree, Refinement, Specialization }` (`set`, `offer`, `shown`); cada origem só escreve o próprio espaço com `offer_choice`, e a tela mostra a primeira pendente em `ChoiceOrigin::BY_PRIORITY`. `ChoiceMade` leva a `origin` que estava na tela e cada consumidor filtra com `option_of`. `offer_refinement` agora também limpa o próprio espaço. `ChoiceOption.art` virou `CardArt` (com recorte), para usar `decree_art`.
- View do Decreto em `src/ui/decree_choice_view.rs` (`DecreeChoiceViewPlugin`): `decree_offer` (só em `Planning`; fita "Decreto", selo "Grátis", nome e texto da carta) e `picked_decree`. A revelação é a da tela genérica.
- Raridade pós-elite removida: `after_elite` (`cards/hand.rs`), `Deal.after_elite`, o parâmetro de `rarity_weights` e `CardBalance.elite_offer_rarity` saíram, com os testes `after_elite_rounds_have_better_odds` e a metade pós-elite de `hand_rarity_follows_the_balance`.
- Bot: `BotRun::settle_choices` responde `ChooseDecree` com uma opção ao acaso do `GameRng` do bot, antes de Aprimoramento e Especialização. `PlanningView` não ganhou campo. A linha de base não foi regenerada; o sorteio novo consome o `GameRng` do jogo no Espólio das rodadas 5 e 10.
- Demo `elite-choice`: abre a escolha com Morte explosiva, Vanguarda e Usura já reveladas (na rodada 1, sem jogar a elite).
