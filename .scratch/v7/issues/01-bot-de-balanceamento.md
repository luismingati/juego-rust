# 01: Bot de balanceamento e linha de base

**What to build:** um comando à parte que joga runs inteiras no `Sim`, sem janela e sem disco, e imprime um relatório.
- Três políticas, cada uma uma função pura que recebe o estado visível do Planejamento e devolve a próxima jogada ou "Batalhar":
  - **aleatória**: qualquer jogada válida, ao acaso;
  - **gulosa**: compra a carta mais cara que cabe no ouro e posiciona no Lote que afeta (ou é afetado por) mais construções;
  - **poupadora**: igual à gulosa, mas só gasta o que passar do ouro necessário para o teto de Juros.
- Nas três, cada Poder é usado no Grito, no centro da massa inimiga, e a Facção, o Aprimoramento e a Especialização são escolhidos ao acaso.
- A mesma seed com a mesma política dá sempre a mesma run.
- O relatório mostra, por política: taxa de vitória, histograma da rodada de derrota, vida média do castelo por rodada, ouro guardado ao apertar "Batalhar" por rodada e taxa de escolha por carta (vezes jogada ÷ vezes oferecida).
- O relatório pode ser salvo num arquivo, e a linha de base (antes das outras mudanças da v7) fica guardada em `.scratch/v7/`.

**Blocked by:** v6 completa (o bot usa o Grito)

**Status:** done

- [x] Estado visível do Planejamento (Mão, ouro, Tabuleiro, Decretos, prévia da Onda) num tipo que as políticas recebem
- [x] Política aleatória, gulosa e poupadora em funções puras testadas com estados montados à mão
- [x] Uso dos Poderes no Grito, no centro da massa inimiga, em função pura testada
- [x] Condutor que joga uma run inteira no `Sim` com uma política e uma seed, incluindo as escolhas de Facção, Aprimoramento e Especialização
- [x] Teste: a mesma seed com a mesma política dá o mesmo resultado; uma run com seed fixa termina em Vitória ou Derrota
- [x] Coleta por run: resultado, rodada final, vida do castelo e ouro guardado por rodada, cartas oferecidas e jogadas
- [x] Agregação em função pura testada e relatório em texto, com opção de salvar em arquivo
- [x] `Sim` acessível fora da compilação de teste, sem entrar no binário do jogo
- [x] Comando em `examples/`, separado do jogo e do `cargo test` (o `cargo run` continua abrindo o jogo), com número de runs, política e Brasão como argumentos; documentado no `CLAUDE.md`
- [x] Linha de base de mil runs por política no Brasão 0 salva em `.scratch/v7/baseline.txt`

## Notas da implementação

- **Assunto novo `src/bot/`**, sem plugin (não tem sistemas): `view.rs` (`PlanningView`), `policy.rs` (`Policy`, `Move`, `next_move`, `valid_moves`, `lot_reach`, `spendable`), `powers.rs` (`CryWatch`, `mass_center`, `cry_volley`), `driver.rs` (`RunConfig`, `BotRun`, `play_run`, `play_runs`, `observe`) e `report.rs` (`RunRecord`, `RoundRecord`, `RunOutcome`, `aggregate`, `render`). O comando é `examples/balance_bot.rs`, que só lê argumentos, chama `play_runs`, `aggregate` e `render` e salva o arquivo.
- **Feature `sim`**: `core::sim` e `bot` são compilados com `#[cfg(any(test, feature = "sim"))]`, e o example tem `required-features = ["sim"]`. O binário do jogo não leva nem o `Sim` nem o bot. Comando: `cargo run --release --features sim --example balance_bot -- --runs 1000 --policy todas --crest 0 --out ARQUIVO` (também `--seed` e `--threads`).
- **Estado visível**: `PlanningView { round, gold, hand, reroll_price, board, decrees, powers, castle, wave, interest_goal }`, montado por `observe(&mut Sim)`. `interest_goal` é o ouro que alcança o teto de Juros (`interest_step` × teto, somando Usura, Casa, Aprimoramento do Mercado e Relíquias). Com o Tesouro do Rei (sem teto) a meta continua sendo a do teto que valeria sem ele, para a poupadora não parar de gastar para sempre. A Reserva não existe ainda: o ticket 02 acrescenta o campo aqui.
- **Políticas**: `next_move(policy, &view, &CardBalance, &mut GameRng) -> Move`, com `Move::{Play, ReplacePower, Reroll, Battle}`.
  - Aleatória: sorteia entre todas as jogadas válidas (cada carta em cada Lote válido, troca de Poder com os espaços cheios, troca de Mão se o ouro paga) mais "Batalhar". Não move construções: mover é de graça e não terminaria.
  - Gulosa: a carta mais cara que tem jogada válida no ouro (empate: a primeira da Mão), no Lote de maior `lot_reach` (empate: o primeiro Lote na ordem do Tabuleiro, o que inclui subir o nível de uma construção igual). Nunca troca a Mão. Com os espaços de Poder cheios, troca o Poder do primeiro espaço.
  - `lot_reach`: Melhoria conta as construções na área que se beneficiam dela; Alojamento conta as construções de tropa na área; as outras construções contam as Melhorias que as alcançam e as beneficiam, mais os Alojamentos (se for construção de tropa).
  - Poupadora: a gulosa com o ouro reduzido de `interest_goal` (`spendable`).
- **Poderes no Grito**: `CryWatch::sounded` detecta a passagem de `BattleStage::Forming` para `Fighting` (uma vez por Batalha). `cry_volley` gasta todos os usos de todos os Poderes no centro de massa dos `WaveEnemy` vivos; o Grito de guerra vai sem alvo, e sem inimigos só ele é usado.
- **Condutor**: `BotRun::start` parte do Conselho, troca o `GameRng` pela seed, põe o Brasão no `RunLoadout` e começa a run; `advance` resolve uma fase. As escolhas (Aprimoramento, Especialização, Facção) saem de um `GameRng` próprio do bot (seed da run com um sal), para não mexer na sequência do jogo. A Batalha roda a 4×: o condutor só manda `CycleBattleSpeed` enquanto a velocidade não é 4×, então ela não gira de volta nas rodadas seguintes.
- **`Sim::at_council_on_one_thread`**: o `Sim` do bot usa o executor de uma thread em todos os schedules. Com o executor paralelo do Bevy, várias runs ao mesmo tempo brigavam pelo mesmo pool de tarefas (10× mais lento). O resultado das runs conferidas foi idêntico nos dois executores. Os testes existentes continuam no executor padrão.
- **Coleta**: por rodada, a vida do castelo e o ouro no momento de apertar "Batalhar". Carta oferecida é cada carta de cada Mão distribuída (a Lendária mantida numa troca de Mão não conta de novo); carta jogada é a que saiu da Mão depois da jogada. A rodada de derrota é a rodada em que a run acabou.
- **Travada**: se uma Batalha passa de 40 000 atualizações (2 500 s de jogo a 4×), a run termina como `RunOutcome::Stalled` e o relatório lista a seed. Não é Vitória nem Derrota.
- **Relatório**: `aggregate` e `render` são puras e testadas. Além do pedido, o texto mostra a vida do castelo em % e a taxa média de escolha (a meta do ticket 11 usa a média).
- **Linha de base** (`.scratch/v7/baseline.txt`, Brasão 0, seeds 1 a 1000): aleatória 0,2% de vitória, gulosa 0,5%, poupadora 0,3%. A rodada 3 concentra cerca de um quarto das derrotas. Rodar o comando duas vezes deu o mesmo arquivo. Ela foi gerada sobre o commit `cf537b8`, antes de qualquer outro ticket da v7; a branch recebeu depois o merge dos Traços de Onda (ticket 04), então rodar o comando na ponta da `v7` já não reproduz esses números.
- **Achado**: a seed 468 da gulosa trava na rodada 5, com 3 monges aliados contra 2 arqueiros inimigos: os monges se curam mais rápido do que os arqueiros ferem, e a Batalha não acaba. É um empate real do jogo, não do bot; fica fora deste ticket.
- **Testes**: 30 novos em `src/bot/`. Os de `driver.rs` jogam runs inteiras e somam cerca de 15 s à suíte.
