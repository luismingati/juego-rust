# 03: Juros com teto crescente

**What to build:** o teto de Juros deixa de ser fixo em 5 e passa a ser 5 + número da rodada. Os Juros continuam +1 a cada 10 de ouro guardado. Usura, o Aprimoramento do Mercado, as Relíquias de Juros e a Casa da Moeda continuam somando ao teto, e o Tesouro do Rei continua tirando o teto. O topo da tela mostra o teto atual junto dos Juros previstos.

**Blocked by:** 01 (Bot de balanceamento)

**Status:** done

- [x] Teto de Juros por rodada em uma única função pura testada (base, crescimento por rodada e as somas que já existem), usada pela regra e pelo topo da tela, que hoje repetem a conta; números no `Balance`
- [x] Teste no `Sim`: com o mesmo ouro guardado acima do teto antigo, os Juros da rodada 10 são maiores que os da rodada 1
- [x] Testes de Usura, Tesouro do Rei, Relíquias e Casa da Moeda continuam passando com o teto novo
- [x] Topo da tela mostra os Juros previstos e o teto da rodada, e "sem teto" com o Tesouro do Rei
- [x] Textos das cartas e Relíquias que citam o teto conferidos
- [x] Política poupadora do bot usa o teto da rodada
- [x] GDD (Espólio) atualizado

## Notas da implementação

- Arquivo novo `src/economy/interest.rs` com a conta única dos Juros: `interest_limit(round, &Decrees, &Board, &RunLoadout, &Balance) -> u32` soma base, crescimento por rodada, Usura, Cofre real, Casa da Moeda e Bolsa do Usurário; `interest_cap(...) -> InterestCap` (`Limit(u32)` ou `NoLimit`) aplica o Tesouro do Rei; `round_interest(gold, round, ...) -> InterestForecast { amount, ceiling }` devolve os Juros e o teto já com o multiplicador do Pacto do Avarento.
- `begin_spoils` (`rounds/mod.rs`) e `update_resource_bar` (`ui/hud.rs`) chamam `round_interest`; o bot (`bot/driver.rs::observe`) usa `interest_limit` para o `interest_goal`, que na rodada 1 passou de 50 para 60 e continua ignorando o "sem teto" do Tesouro do Rei.
- Números no `Balance`: `rounds.interest_base_cap = 5` e `rounds.interest_cap_per_round = 1` (ao lado de `rounds.interest_step = 10`). `decrees.base_interest_cap` saiu.
- Renomeações e remoções: `cards::decrees::interest_cap` virou `usury_interest_cap` e devolve só a parcela da Usura; `rounds::interest` mudou para `economy::interest::interest` e recebe `InterestCap`; saíram `rounds::treasure_interest_cap` e `RelicEffects::interest` (a Bolsa entra em `interest_limit` e o Pacto em `round_interest`).
- A rodada da conta é `RoundState.round`: a rodada vencida em `begin_spoils` e a rodada corrente no topo durante o Planejamento e a Batalha, que são a mesma.
- Topo da tela: `gold_label(gold, InterestForecast)` mostra sempre os Juros e o teto, `120 (+6/6)`, inclusive com Juros zero (`7 (+0/6)`); com o Tesouro do Rei, `620 (+62, sem teto)`. Com o Pacto do Avarento o teto mostrado já vem dobrado, para bater com o que o Espólio paga.
- Textos conferidos (Usura, Cofre real, Bolsa do Usurário, Casa da Moeda, Tesouro do Rei): nenhum cita o valor da base, então ficaram como estavam. GDD atualizado no Espólio (§2) e no Topo (§8).
- Testes: puros e o do `Sim` (rodada 10 paga mais que a rodada 1 com 300 de ouro: 15 contra 6) em `economy/interest.rs`; os testes de Usura, Casa da Moeda, Relíquias e Tesouro do Rei passaram a contar o teto da rodada 1 (base + 1).
- `.scratch/v7/baseline.txt` não foi regenerado: os números da poupadora mudam com a meta nova.
