# 12: Gulosa "tropas primeiro" e rebalanceamento

**What to build:** o ticket 11 mostrou que a política gulosa não serve de jogador médio: ela compra a carta mais cara que cabe, que quase sempre é um Decreto, e perde com o Quartel inicial e meia dúzia de Decretos. Este ticket muda a política e refaz o balanceamento a partir dela.

- A gulosa passa a preferir construção de tropa (Quartel, Arquearia, Lançaria, Monastério) a qualquer outra carta. Dentro de cada grupo, continua valendo "a mais cara que cabe no ouro". O posicionamento, a Reserva, os Poderes no Grito e as escolhas ao acaso não mudam.
- A poupadora herda a mesma preferência, mantendo a regra de só gastar o que passa do ouro do teto de Juros.
- A aleatória não muda.
- Com a política nova, ajustar os números do `Balance` até as metas do ticket 11, no Brasão 0:
  - a gulosa vence entre 40% e 60% das runs;
  - a aleatória vence menos de 5%;
  - as derrotas ficam entre as rodadas 6 e 15, e nenhuma rodada concentra mais de um terço delas;
  - nenhuma carta tem taxa de escolha da gulosa abaixo de um quinto da média;
  - nos Brasões I a V, a vitória da gulosa cai a cada Brasão, sem chegar a zero no V.

O que pode ser mexido nos números é o mesmo do ticket 11. Regras do jogo não mudam. Se uma meta não fechar, o ticket registra até onde chegou e por quê.

**Blocked by:** 11 (Balanceamento com o bot)

**Status:** done (ponto aceito pelo usuário em 2026-12-21: gulosa 38,9% e aleatória 5,6%, metas atingidas na margem de mil runs; ver Notas)

- [x] Gulosa e poupadora preferem construção de tropa, com testes puros da política
- [x] Relatório de mil runs por política com a política nova e os números atuais, salvo em `.scratch/v7/` (`tropas-primeiro-antes.txt`)
- [ ] Ajustes no `Balance` até as metas, com o relatório final salvo em `.scratch/v7/` (parcial: `tropas-primeiro-depois.txt`; a gulosa fica 1,1 ponto abaixo da faixa e a aleatória 0,6 acima do teto)
- [x] Conferência nos Brasões I a V (`tropas-primeiro-brasao-1.txt` a `-5.txt`)
- [x] Testes que fixam números alterados atualizados, e GDD onde cita números mudados (o GDD não cita nenhum deles)
- [ ] Ticket 11 fechado com referência a este; notas com o que mudou, por quê e as metas que não fecharam (o 11 continua aberto: as metas não fecharam)

## Notas da implementação

### Política

`greedy_move` em `src/bot/policy.rs` ordena as cartas jogáveis por (é construção de tropa, preço). Construção de tropa é a carta de construção cujo tipo cria tropa: Quartel, Arquearia, Lançaria e Monastério. Sem construção de tropa jogável no ouro disponível, vale a regra antiga: a mais cara que cabe, seja Decreto, Melhoria, Poder ou Torre. A poupadora usa a mesma função com o ouro que passa do teto de Juros. A escolha do que guardar na Reserva, o posicionamento e a aleatória não mudaram. A linha da gulosa na spec foi ajustada.

### O que mudou no `Balance`

| Número | Antes | Depois | Por quê |
| --- | --- | --- | --- |
| `waves.elite_budget_multiplier` | 1,2 | 1,0 | As rodadas de elite matam sem separar quem joga bem de quem joga mal. Na rodada 5 a gulosa perdia quase tanto quanto a aleatória. Sem o bônus, as derrotas das rodadas 4 e 5 caem de 8,9% para 4,6% das derrotas da gulosa. |
| `waves.early_growth` | 1,32 | 1,34 | Compensa o item acima: o orçamento da rodada 7 sobe de 47,6 para 52,1, e todas as seguintes sobem 4,5. As rodadas 7 a 9 são as que mais separam a gulosa da aleatória. |
| `cards.prices.decree` | 50 | 35 | A gulosa joga 4 vezes mais Decretos que a aleatória, então o Decreto mais barato ajuda mais a ela. Passa a custar o mesmo que uma Melhoria comum. |

Testes atualizados: os de orçamento em `src/rounds/waves.rs`. O GDD não cita nenhum desses números.

### Antes e depois (Brasão 0, mil runs, seeds 1 a 1000)

"Ticket 11" é o `depois-v7.txt` (política antiga). "Antes" é a política nova com os números do ticket 11. "Depois" é a política nova com os números acima.

| Política | Ticket 11 | Antes | Depois |
| --- | --- | --- | --- |
| aleatória | 4,3% | 4,0% | 5,6% |
| gulosa | 6,6% | 31,1% | 38,9% |
| poupadora | 2,6% | 17,5% | 24,0% |

Derrotas da gulosa por rodada:

| Rodada | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Antes (689 derrotas) | 6 | 55 | 29 | 75 | 87 | 59 | 188 | 28 | 45 | 27 | 18 | 72 |
| Depois (610 derrotas) | 1 | 27 | 16 | 73 | 73 | 66 | 157 | 24 | 32 | 31 | 22 | 88 |

Ouro guardado pela gulosa ao Batalhar: 11 a 19 até a rodada 6, 243 na 10 e 1330 na 15. Ela não troca a Mão, então do meio da run em diante o ouro sobra.

### Metas

| Meta | Resultado | Fechou? |
| --- | --- | --- |
| Gulosa vence entre 40% e 60% | 38,9% (com mil runs, de uns 36% a 42%) | não, por 1,1 ponto |
| Aleatória vence menos de 5% | 5,6% (de uns 4,2% a 7%) | não, por 0,6 ponto |
| Derrotas entre as rodadas 6 e 15 | 28 de 610 (4,6%) nas rodadas 4 e 5; eram 61 de 689 (8,9%) | não |
| Nenhuma rodada com mais de um terço das derrotas | a maior é a rodada 10, com 25,7% | sim |
| Nenhuma carta abaixo de um quinto da média da gulosa | média 82,0%, piso 16,4%; a menor é o Alojamento, com 55,4% | sim |
| Brasões I a V: a gulosa cai sem zerar no V | 24,3% / 18,3% / 6,7% / 3,3% / 3,3% (300 runs cada) | não zera; cai do I ao IV e empata entre o IV e o V (10 vitórias em cada) |

### Por que parou aqui

Foram 17 variantes medidas (o combinado era umas 12), com 200 a 400 runs da gulosa e, da metade em diante, mil da aleatória, porque com 300 runs a aleatória oscila de 4% a 6% sem que nada mude.

Todas as variantes caem na mesma curva: a gulosa só sobe se a aleatória subir junto. Quando a aleatória está em 5%, a gulosa fica entre 32% e 37%; para a gulosa passar de 40%, a aleatória vai a 7% ou mais.

| Variante (sobre os números do ticket 11) | Gulosa | Aleatória |
| --- | --- | --- |
| Nenhuma | 31,1% | 4,0% |
| `elite_budget_multiplier` 1,0 (200 runs) | 38,0% | 7,5% |
| Elite 1,0, vida da elite 3, `early_growth` 1,34, `late_increment` 9 (300 runs) | 36,7% | 5,3% |
| Elite 0,9, `early_growth` 1,35 (300 runs) | 33,3% | 6,0% |
| Elite 1,0, vida do chefe 18, `early_growth` 1,34 (300 runs) | 37,3% | 6,0% |
| Decreto a 40 (300 runs) | 39,0% | 6,0% |
| Decreto a 40, Poder a 30 (300 runs) | 37,3% | 6,3% |
| Decreto a 35 | 36,8% | 5,6% |
| Decreto a 25 | 44,2% | 8,8% |
| Ouro por ponto de Onda 0,5 e renda 48 | 23,8% | 3,7% |
| Ouro por ponto de Onda 1,5 | 37,5% | 8,7% |
| Renda 50 | 34,2% | 8,4% |
| Elite 1,0, crescimento até a rodada 8, `late_increment` 5 | 34,2% | 6,2% |
| A mesma, com Decreto a 35 | 42,0% | 7,6% |
| Decreto a 35, elite 1,0, `early_growth` 1,36 | 32,5% | 5,0% |
| **Decreto a 35, elite 1,0, `early_growth` 1,34 (entregue)** | **38,9%** | **5,6%** |

- **A aleatória não é um piso fraco.** Ela sorteia entre as jogadas válidas, e cada Lote livre conta como uma jogada. Uma construção tem 9 ou mais jogadas e um Decreto tem 1, então ela constrói quase sempre e gasta o ouro todo (guarda 20 a 40 nas primeiras rodadas). Ainda troca a Mão, coisa que a gulosa não faz.
- **Ouro não separa as duas.** Mais renda ou mais ouro por Onda dobra a vitória da aleatória e dá 3 a 6 pontos à gulosa.
- **A curva das Ondas também não.** Achatar as elites e endurecer o meio muda onde as derrotas caem, mas não a relação entre as duas políticas.
- **O preço do Decreto separa um pouco**, e por isso entrou.
- **A rodada 10 segue sendo o maior degrau**: 16% de todas as runs da gulosa morrem nela, com orçamento 86 ou 76. O que pesa ali não é o orçamento; a causa não foi investigada.

O ponto entregue é o que deixa as duas metas mais perto ao mesmo tempo. Se a aleatória abaixo de 5% for inegociável, voltar `cards.prices.decree` a 50, `elite_budget_multiplier` a 1,2 e `early_growth` a 1,32 devolve 31,1% e 4,0%.

Para fechar as duas metas seria preciso mexer em regra ou em política, o que está fora deste ticket. Dois caminhos: tirar da aleatória o peso por Lote (sortear a carta e depois o Lote), o que a deixa mais perto de um piso; ou investigar a rodada 10.

### Runs travadas

- Antes: 1 de 3000 (poupadora, seed 428). Depois: 4 de 3000 (aleatória, seeds 702 e 823; gulosa, seed 732; poupadora, seed 363). Nos Brasões I a V, nenhuma em 1500.
- Nas amostras de ajuste apareceram de 0 a 2 por amostra. A causa não foi investigada nem corrigida neste ticket.
