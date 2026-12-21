# 03: Vitória e Reinado

**What to build:** derrotar o chefe da rodada 15 grava a Vitória na hora e abre "Encerrar" ou "Continuar reinando". Quem continua recebe o Espólio e segue até o castelo cair ou até encerrar pela Pausa, com Ondas que aceleram e um chefe a cada 5 rodadas. Neste ticket o chefe ainda é o lanceiro atual. A Vitória vira um marco, separado do fim da run (ver "Fim da run", "Calendário" e "Curva do Reinado" na spec).

**Blocked by:** 01 ("Dia" na tela)

**Status:** done

- [x] Derrotar o chefe da 15 grava uma vez a vitória, o Brasão e os marcos, antes de o jogador escolher
- [x] Encerrar na tela de Vitória entrega o Tributo e volta ao Conselho
- [x] "Continuar reinando" leva ao Espólio com o ouro do dia e a escolha de Facção para a rodada 16
- [x] O castelo cair no Reinado mantém a Vitória, conta uma run só, entrega um Tributo só, e a tela final mostra "venceu" e o dia alcançado
- [x] No Reinado a Pausa tem "Encerrar reinado", que entrega o Tributo; antes da Vitória o botão não existe
- [x] O desempenho do Tributo conta a vitória e todas as rodadas vencidas
- [x] O recorde aparece no Conselho e na tela final, e Perfis antigos continuam carregando
- [x] O calendário é uma função pura: chefe em 15, 20, 25..., respiro na rodada seguinte à morte do chefe, sem elites no Reinado; até a 14 nada muda
- [x] Da 16 em diante o orçamento e a vida crescem de forma composta, com números próprios no `Balance`, e a curva até a 15 fica igual
- [x] A câmera lenta do golpe final vale para todos os chefes
- [x] Demo de captura da tela de Vitória com as duas opções; GDD atualizado (Batalha, Ondas, Entre runs e a lista de depois do MVP)

## Notas da implementação

- **Calendário** (`rounds/calendar.rs`): `calendar(round, &BossHistory, &WaveBalance)` devolve `CalendarRound { round, kind, boss_due }`. `BossHistory` guarda o Chefe vivo, a primeira queda (a Vitória) e a última. `WavePlan` e `FactionOption` carregam o `CalendarRound`, e `round_budget`, `plan_wave`, `faction_for_round` e `preview_highlight` leem dele.
- **Vitória**: a mensagem `VictoryWon` sai no tick do golpe, só na primeira queda, e grava vitórias, Brasão e marcos. O fim da run é a entrada em `RunPhase::Retired` (encerrou) ou `Defeat` (castelo caiu), que grava a run e o recorde e entrega o Tributo.
- **Brecha da rodada 16 já fechada**: sem o Chefe morto não há Vitória, então `BossHistory::alive` já é marcado no Vazamento, e a rodada seguinte é `WaveKind::Rematch` (Onda normal da Facção Preta com o Chefe). Falta ao 04 guardar a vida que sobrou: por ora ele volta com a vida cheia. Falta também mostrar isso na prévia.
- Na câmera lenta do golpe final o castelo não cai. No fim dela a escolta some sem pagar ouro; a fuga animada fica para os tickets dos Chefes.
- `RoundBalance::final_round` saiu: era uma cópia de `WaveBalance::boss_round`.
- Números novos, provisórios até o ticket 14: orçamento ×1,12 e vida ×1,08 por rodada a partir da 16.
- "Reiniciar" na Pausa do Reinado perde o recorde e o Tributo daquela run, como fechar o jogo. A Vitória fica.
- O bot ainda para na tela de Vitória; continuar reinando é do ticket 13.
- Demos novas: `reign-end` e `reign-pause`; `victory` mostra as duas opções.
