# 12: Teto de 250 inimigos

**What to build:** a Onda para de crescer em 250 inimigos, e o orçamento que passar disso vira vida e dano para todos. O Reinado fica mais difícil sem travar o jogo.

**Blocked by:** 03 (Vitória e Reinado)

**Status:** done

- [x] Nenhuma Onda tem mais de 250 inimigos, inclusive com o bônus de unidades do Brasão
- [x] O orçamento que sobra vira vida e dano, e a força total da Onda continua crescendo a cada rodada
- [x] Abaixo do teto nada muda
- [x] Vazamento e ouro por abate continuam proporcionais à força total da Onda
- [x] A prévia mostra que os inimigos estão reforçados
- [x] FPS da demo `horde`, medido em release com 250 inimigos reforçados, registrado no ticket; GDD atualizado

## Notas da implementação

- Teto em `WaveBalance::enemy_cap` (250), aplicado em `plan_wave_for`, com o Chefe e as unidades extras do Brasão dentro da conta. A Onda é comprada como antes e só então cortada em passos iguais, o que mantém a proporção de elites e tipos. A compra para num orçamento que já enche o teto, para um dia muito alto não criar listas enormes.
- `WavePlan::empowerment` é a força total dividida pela força que coube (1,0 abaixo do teto). Vida e dano são ambos multiplicados por ele: 250 inimigos com fator 2 somam a mesma vida e o mesmo dano de 500. `WavePlan::total_points` é a força total, com o excesso.
- O fator vale para todos, Chefe inclusive ("para todos", na spec). O Chefe que volta ferido (04) mantém a vida absoluta que sobrou; nele o fator muda só o dano.
- Em campo, cada inimigo da Onda leva o componente `Empowered`. Quem criar inimigos no meio da Batalha (reforços do Profeta, 06) insere `Empowered(schedule.empowerment())` para eles terem a força do dia, e conta os vivos contra `enemy_cap`.
- O ouro por abate é arredondado por inimigo, como já era, então perto do teto a soma pode variar uns 10% em torno do proporcional. Bônus fixos por abate (Tesouraria, Mercado) não crescem com o fator.
- Com a curva provisória do Reinado, o teto só é atingido depois da rodada 26 em todas as Facções testadas.
- Prévia e carta do Espólio mostram "Reforçados: +X% de vida e dano" (na revisão da v8 virou "Força extra: +X% de vida e dano", para não se confundir com os Reforços do Profeta). Demo nova: `empowered`.
- A demo `horde` passou a ter 500 tropas contra 250 inimigos com fator 2 (a força de 500).

### Desempenho (release, `JUEGO_DEMO=horde JUEGO_OFFSCREEN=1`, execuções alternadas)

| | FPS médio na luta | Média | Instruções do processo |
|---|---|---|---|
| Antes, 500 inimigos | 54,8 · 55,9 · 53,0 · 57,7 · 57,4 | 55,8 | 83,2 e 83,5 bilhões |
| Depois, 250 reforçados | 57,6 · 50,7 · 59,2 · 59,9 · 50,1 | 55,5 | 67,2 e 63,8 bilhões |

- Em janela, 2 execuções de cada: 56,3 e 58,2 antes; 56,2 e 56,3 depois.
- Carga da máquina (`uptime`, 1 min) entre 18 e 25 em 8 núcleos nessas execuções, por causa dos outros agentes. Mais tarde, com carga entre 8 e 13: 51,9 e 58,3 antes; 60,0 e 47,8 depois.
- O FPS não mostra ganho: a variação entre execuções é maior que a diferença. Como a média nunca passa de 60 nem com a carga menor (o 06 da v6 registrou de 290 a 410 fps fora da janela), parece haver um limite de quadros do sistema nesta sessão, não confirmado. Vale repetir com a máquina livre e a tela ativa.
- As instruções, que quase não dependem da carga, caíram cerca de 21% no processo inteiro.
- O binário "depois" já incluía o ticket 02.
