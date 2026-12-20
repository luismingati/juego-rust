# 05: Espólio com 3 opções e prêmio pelo risco

**What to build:** a escolha do inimigo no Espólio passa de 2 para 3 opções, e o prêmio deixa de vir da Facção.
- As opções são sempre Vermelha, Amarela e Roxa, nessa ordem. A escolha já existe para a rodada 2, como hoje: ali as três opções vêm sem Traço e com o prêmio de ouro pequeno. As elites e o chefe continuam fixos.
- Da rodada 3 à 8, as opções têm 0, 1 e 1 Traços. Da rodada 9 em diante, têm 0, 1 e 2. Qual Facção recebe cada quantidade é sorteado, e os Traços de opções diferentes são diferentes.
- O prêmio vem do número de Traços e aparece na opção antes da escolha:
  - **0**: ouro pequeno (o prêmio atual da Vermelha);
  - **1**: um entre ouro maior, Rara garantida na próxima Mão e reparo do castelo;
  - **2**: um entre Decreto aleatório grátis e "Expandir território" grátis.
- Um prêmio que não pode ser entregue não entra no sorteio (expandir com o Tabuleiro 5×5, reparo com o castelo inteiro).
- O ouro é pago no Espólio da Onda escolhida, como hoje. A Rara, o reparo, o Decreto e a expansão chegam no começo do Planejamento seguinte.
- Se na entrega o prêmio não puder mais ser dado (castelo inteiro, Tabuleiro 5×5), vira o ouro maior.

**Blocked by:** 04 (Traços de Onda)

**Status:** done

- [x] Sorteio das 3 opções em função pura testada: três Facções, quantidades de Traço por rodada, Traços diferentes entre opções, mesma seed dá o mesmo resultado
- [x] Sorteio do prêmio por número de Traços em função pura testada, sem prêmios que não podem ser entregues
- [x] Prêmios novos: reparo do castelo, Decreto grátis e expansão grátis, entregues no começo do Planejamento seguinte; valores no `Balance`
- [x] Testes de "duas opções" e de "prêmio pela Facção" atualizados
- [x] Entrega da Rara sem zerar as trocas grátis da Mão; teste
- [x] Teste no `Sim`: um prêmio que deixou de ser possível entre o sorteio e a entrega vira o ouro maior
- [x] Testes no `Sim`: as opções para a rodada 2 são três Facções sem Traço; as opções para a rodada 3 são três Facções com exatamente uma sem Traço; escolher uma opção planeja a Onda com aquela Facção e aqueles Traços; cada tipo de prêmio é entregue como mostrado
- [x] Teste no `Sim`: com o Tabuleiro 5×5, nenhuma opção oferece expansão
- [x] Tela do Espólio com 3 opções, cada uma com composição, Traços e prêmio
- [x] O bot escolhe entre as 3 opções ao acaso
- [x] Demo `traits`; `CLAUDE.md` e GDD (Espólio e Ondas) atualizados

## Notas da implementação

- Tudo em `src/rounds/enemy_choice.rs`. `FACTION_OPTIONS` e `faction_reward` saíram; `FactionReward` ganhou `CastleRepair`, `FreeDecree` e `FreeExpansion`. Tipo novo `RewardLimits { castle_wounded, can_expand }` com `allows(reward)`.
- Funções puras: `option_trait_counts(round, rounds)` (`[0,0,0]`, `[0,1,1]` ou `[0,1,2]`), `rewards_for(traits, round, rounds, limits)` (os prêmios possíveis), `draw_reward`, `reward_at_delivery` (prêmio impossível vira o ouro maior), `small_reward_gold`, `large_reward_gold` e `faction_options(round, rounds, waves, limits, rng)`, que embaralha as quantidades entre Vermelha, Amarela e Roxa (sempre nessa ordem) e sorteia os Traços com `draw_traits`, passando os já tomados.
- Números em `Balance.rounds`: `red_reward_gold` virou `small_reward_gold = 10` e `yellow_reward_gold` virou `large_reward_gold = 20` (os dois ainda somam `reward_gold_per_round = 2` por rodada); novos `reward_repair_fraction = 0.4`, `first_trait_round = 3` e `two_trait_round = 9`.
- `offer_factions` monta os `RewardLimits` com o castelo e o Tabuleiro do momento do Espólio. `deliver_reward` (no lugar de `grant_rare_card`, em `OnEnter(Planning)` depois de `deal_new_hand`) entrega a Rara, o reparo, o Decreto e a expansão no Planejamento logo depois da escolha, antes da Onda escolhida (é o que diz a seção "Espólio com 3 opções" da spec; a nota final da spec fala em "uma Batalha depois", e ficou valendo a seção). O ouro continua pago por `begin_spoils` no Espólio da Onda escolhida.
- Prêmio impossível na entrega: `deliver_reward` troca o prêmio da opção guardada em `EnemyChoice.chosen` por `Gold(large_reward_gold)`, e o ouro sai no Espólio daquela Onda, como qualquer prêmio de ouro.
- O Decreto de prêmio é sorteado na entrega pela função única `draw_reward_decree(rng)`, hoje uniforme sobre `Decree::ALL` e sem custo; o ticket 07 põe o peso de Arquétipo ali.
- A Rara agora só troca as cartas da Mão (`hand.slots`), sem refazer a `Hand`, então as trocas grátis ficam. `with_rare_card` passou a trocar a última carta que não é Lendária: antes a Rara podia apagar a Lendária oferecida como 4ª carta.
- Tela (`src/ui/spoils_view.rs`): 3 cartas lado a lado, cada uma com composição, Traços e prêmio; `reward_label(reward, &RoundBalance)` e `reward_icon`. O texto do prêmio quebra em duas linhas dentro da carta.
- Demo `traits` (`run_traits_demo`, em `spoils_view.rs`): abre o Espólio depois da rodada 10 com o castelo ferido e seed fixa; conferida por captura (ouro pequeno, reparo com 1 Traço, Decreto com 2 Traços).
- O bot (ticket 01) ainda não estava na `v7` quando este ticket foi feito: ele escolhe a opção mandando `ChooseFaction { option }` com um índice de `0..EnemyChoice.options.len()`.
