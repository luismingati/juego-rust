# 05: Formação e Grito

**What to build:** a Batalha começa pela Formação.
- A Onda vem pela direita e as tropas saem da esquerda. Os dois exércitos se posicionam frente a frente dos lados da Linha central, com 3 tiles entre as Linhas de frente.
- Cada tipo forma colunas verticais centralizadas: guerreiros, lanceiros, arqueiros, monges, com a profundidade da Retaguarda proporcional ao range. Quando a coluna enche, abre outra atrás; o bloco cresce para trás e para os lados, nunca para a frente.
- Os Corredores inimigos ficam nas pontas, e o chefe no centro da primeira coluna.
- Ninguém ataca durante a Formação, nem as torres.
- O Grito ("Ao ataque!" na tela, com leve tremor de câmera) vem quando todos estão formados, ou no máximo 8 s depois do início. Então a IA do ticket 04 assume. Quem não chegou entra na luta de onde estiver, e quem nasce durante a Batalha entra direto na luta.
- A Formação obedece à velocidade da Batalha (os 8 s são tempo de jogo), e a velocidade escolhida se mantém de uma rodada para a outra, para a Formação não virar tempo morto em 4×.

**Blocked by:** 04 (IA simples)

**Status:** done

- [x] Linha central e tempo máximo da Formação no `Balance`
- [x] Posições da Formação em função pura testada: ordem por tipo, profundidade por range, colunas centralizadas, nova coluna atrás quando enche, Corredores nas pontas, chefe no centro, espelhada para o lado inimigo
- [x] Regra do Grito em função pura testada (todos formados ou tempo máximo)
- [x] Testes no `Sim`: os dois lados formam com 3 tiles (± tolerância) entre as frentes e a Retaguarda atrás; com o dobro de unidades a frente fica no mesmo lugar; ninguém (unidades e torres) causa dano antes do Grito; Grito aos 8 s com um retardatário; tropa criada durante a luta entra direto em combate
- [x] Testes no `Sim`: em 4×, a Formação termina em um quarto do tempo real; a velocidade escolhida numa Batalha continua na seguinte
- [x] Texto "Ao ataque!" e tremor no Grito (view)
- [x] Demo `charge`: os dois exércitos formados um instante antes do Grito; `CLAUDE.md` atualizado

## Notas da implementação

- `units/formation.rs`: `formation_slots` (função pura) recebe os `Recruit` de um lado (tipo, range, Papel, chefe), o `Side` e o `Field` (Linha central, meia-distância, retângulo andável, espaçamento, fração de profundidade). Colunas enchem do centro para fora; a Retaguarda começa a `range × rear_depth_share` (0,4) da frente ou logo atrás das colunas anteriores, o que for mais fundo; Corredores vão para as pontas de cima e de baixo do bloco; o chefe abre a primeira coluna, no centro.
- `units/battle_cry.rs`: recurso `BattleStage` (`Fighting` por padrão, `Forming` ao entrar em `RunPhase::Battle`). No primeiro passo depois de a Onda surgir, todas as unidades vivas recebem `FormationSlot` + `MoveTarget`. "Formado" = perto do posto (`formation_tolerance`, meio tile) ou já parou de marchar (caminho bloqueado conta como formado). O Grito (`cry_due`) troca para `Fighting`, tira posto e caminho de todos e emite `BattleCry`.
- Durante a Formação, `think`, `guide_monks` e o `CombatStep::Resolve` inteiro (golpes e torres) ficam parados pela condição `battle_unleashed`. Quem nasce durante a Formação fica parado até o Grito; quem nasce depois luta direto.
- **Sim/sandbox**: como `BattleStage` começa em `Fighting` e só vira `Forming` ao entrar na fase de Batalha, unidades criadas com `spawn_player`/`spawn_enemy` fora de uma Batalha real lutam direto, e os testes antigos continuam valendo.
- Velocidade: saiu o reset em `OnEnter(Planning)`; a velocidade só volta a 1× numa run nova (`RunSetup`).
- Balance: `central_line` (tile 27), `formation_half_gap` (1,5 tile), `formation_max_secs` (8), `formation_tolerance`, `rear_depth_share`.
- View: `units/battle_cry_view.rs` mostra "Ao ataque!" por 1 s (entra rápido, cresce e some) e dá um tremor leve de câmera.
- Demo `charge` usa o Tabuleiro da demo `battle` e o recurso `HoldBattleCry` para segurar o Grito. A demo `battle` agora captura aos 11 s, para ficar em plena luta depois da Formação.

