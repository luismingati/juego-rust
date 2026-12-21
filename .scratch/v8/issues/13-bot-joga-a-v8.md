# 13: Bot joga a v8

**What to build:** o bot troca a Mão, compra níveis e Obras, faz as escolhas do Chefe e continua reinando, e o relatório mostra até onde cada política chega.

**Blocked by:** 05 (Chefes: Conquistador e Guardião), 07 (Traço permanente e Decreto do Chefe), 10 (Obras: Segunda Reserva e Corte ampliada), 11 (Exaustão) e o ticket 12 da v7 (Gulosa tropas primeiro)

**Status:** done

- [x] Sem carta que caiba, a gulosa compra, nessa ordem: nível da construção de tropa mais forte, Muralhas com o castelo abaixo da metade, Torreão, Obras únicas e troca de Mão; a poupadora faz o mesmo com o que passa do teto de Juros
- [x] A aleatória inclui níveis e Obras nas jogadas válidas
- [x] O bot usa os dois espaços da Reserva e escolhe o Traço permanente ao acaso
- [x] Todas continuam reinando depois da Vitória, com um teto de rodadas de segurança
- [x] O relatório separa vitória de rodada final e mostra média, mediana e maior dia, ouro parado no Reinado, quedas por Chefe e Batalhas que chegaram à Exaustão
- [x] A mesma seed com a mesma política continua dando a mesma run
- [x] Linha de base de mil runs por política salva na pasta da v8; `CLAUDE.md` atualizado

## Notas da implementação

- Ordem da gulosa: carta que cabe, guardar na Reserva a carta que não coube, nível, Muralhas (castelo abaixo da metade), Torreão, Segunda Reserva, Corte ampliada, troca de Mão. A poupadora usa a mesma ordem com o que passa do teto de Juros. Guardar vem antes porque é grátis e a troca descartaria a carta.
- "Construção de tropa mais forte" é a de maior nível entre as que podem subir (3 ou mais); no empate, a que recebe mais Melhorias e Alojamentos. Se o ouro não paga a dela, o bot passa para as Muralhas, sem subir uma mais fraca.
- `next_move` e `valid_moves` recebem o `Balance` inteiro, e `PlanningView` tem `works`.
- `RunRecord` separa `victory` (rodada em que o primeiro Chefe caiu) de `ending` (`Fallen`, `Capped`, `Stalled`) e `final_round`. Teto de segurança: `SAFETY_ROUND` = 100.
- O relatório percorre `Boss::ALL` e `Work::ALL`. Além do pedido, mostra chegadas e revanches por Chefe, compras de níveis, Obras e trocas, e quantas runs passam da rodada 50, porque o 14 tem metas sobre isso. Os rótulos usam "Rodada", como o GDD manda para o relatório do bot.
- **Quebra corrigida**: `equip_board_towers` podia equipar uma Torre que `sync_board_buildings` removia no mesmo passo, e o jogo caía quando o Tabuleiro mudava em dois passos seguidos com uma Torre especializada. A ordem entre os dois era indefinida; agora equipar vem depois. O teste `a_specialized_tower_rebuilt_in_consecutive_steps_is_equipped` falhava antes.

### Linha de base (`.scratch/v8/baseline.txt`, Brasão 0, mil runs por política, quatro Chefes)

| | Aleatória | Gulosa | Poupadora |
|---|---|---|---|
| Vitórias | 4,3% | 47,6% | 34,5% |
| Rodada final de quem venceu: média, mediana | 31,6 e 20 | 51,7 e 40,5 | 60,4 e 58 |
| Passaram da rodada 50 (de quem venceu) | 14,0% | 44,7% | 59,4% |
| Teto de segurança | 5 | 78 | 85 |
| Travadas | 0 | 0 | 0 |
| Runs derrubadas: Conquistador, Guardião, Caçadora, Profeta | 9, 13, 6, 2 | 49, 60, 5, 11 | 17, 17, 2, 10 |

A mesma versão foi rodada duas vezes, com 1 e com 2 threads (12 runs por política), e deu o mesmo relatório.

### Para o 14

- **A economia dispara.** O preço do nível cresce em linha reta (+50) e o ganho é composto (×1,25), enquanto o ouro cresce com a Onda. Na gulosa são 812 mil níveis em mil runs, e quase metade de quem vence passa da rodada 50.
- **O ouro médio do Reinado engana**: use a mediana. O bot faz no máximo 200 jogadas por Planejamento, e nas runs que disparam o ouro acumula por isso a partir da rodada 58, mais ou menos.
- **Limites numéricos nessas runs**: o nível é `u8` e, em 255, `RaiseConstruction` ainda cobra sem subir; o ouro é `u32` e chegou a 4,29 bilhões, a um passo de estourar. Nada foi mudado aqui; com a curva ajustada não devem ser alcançados.
- **Exaustão quase não acontece** (0,02% a 0,07% das Batalhas).
- **Caçadora e Profeta derrubam bem menos** que Conquistador e Guardião.

### Desempenho

- As três mil runs levaram uns 37 minutos com 6 threads, com a máquina dividida. Um núcleo faz uma run que cai na 15 em 0,9 s (0,06 s por rodada) e uma que vai até a 100 em 17 s (média de 0,17 s por rodada).
- Amostra de 15 s da gulosa (`sample`): cerca de 40% do tempo em `separate_units`, 26% em `think`, 3% em `guide_monks`. As consultas ao `SpatialGrid` dominam os dois primeiros, e o hash padrão (SipHash) das células aparece entre os maiores custos. O planejamento do bot não pesa. Um hash mais barato no `SpatialGrid` é o primeiro candidato se o 14 precisar de medições mais rápidas; não foi testado.
- Derrubar o teto de segurança também encurta a medição enquanto a curva deixar runs dispararem.
