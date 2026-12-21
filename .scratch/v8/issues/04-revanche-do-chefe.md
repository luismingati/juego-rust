# 04: Revanche do Chefe

**What to build:** quando as tropas caem e o castelo aguenta, o Chefe volta na rodada seguinte com a vida que sobrou, junto da Onda normal daquele dia, até um dos dois cair. Fecha a brecha de vencer a run sem matar o chefe.

**Blocked by:** 03 (Vitória e Reinado)

**Status:** done

- [x] O Chefe volta com a mesma vida absoluta com que terminou a Batalha anterior
- [x] A Onda da revanche é a normal da rodada, da Facção Preta, sem escolha no Espólio
- [x] Vencer uma Onda sem derrotar o Chefe pendente nunca dá a Vitória; derrotá-lo na 16 ou depois dá
- [x] A prévia mostra que o Chefe volta e com quanta vida
- [x] Com um Chefe vivo na rodada 20, nenhum outro aparece; o próximo vem no primeiro múltiplo de 5 depois da queda
- [x] A rodada seguinte à queda é de respiro, também depois de uma revanche (exceto queda na véspera de um múltiplo de 5, ver notas)
- [x] A run nova começa sem Chefe pendente; GDD atualizado

## Notas da implementação

- `BossHistory::alive` virou `survivor: Option<Health>`: a vida atual e a máxima com que o Chefe terminou a Batalha. A máxima fica a da primeira Batalha, para a porcentagem (e a fúria do 05) não mudar com a rodada. `CalendarRound::survivor` leva o valor à prévia.
- A vida é aplicada em `scale_wave_enemy_health`. A prévia usa `PreviewHighlight::BossReturns { percent }`, com mínimo de 1%.
- Exceção ao respiro, vinda do 03: queda na 19 (ou 24...) deixa o próximo Chefe já na rodada seguinte, porque o critério do primeiro múltiplo de 5 depois da queda ganha do respiro. Nesse caso o anúncio de 3 rodadas antes não acontece: o 05 decide quando sortear.
- Demo `rematch`.
