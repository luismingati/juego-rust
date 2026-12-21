# 11: Balanceamento com o bot

**What to build:** ajustar os números do `Balance` com o relatório do bot, comparando com a linha de base do ticket 01, até as metas no Brasão 0:
- a política gulosa vence entre 40% e 60% das runs;
- a aleatória vence menos de 5%;
- as derrotas ficam entre as rodadas 6 e 15, e nenhuma rodada concentra mais de um terço delas;
- nenhuma carta tem taxa de escolha da gulosa abaixo de um quinto da média.

O que pode ser mexido: orçamento e crescimento das Ondas, vida dos inimigos, preços, renda, teto de Juros, números dos Traços, valores dos prêmios e números e tetos das 9 cartas novas. Regras não mudam neste ticket; se uma meta só fechar mudando regra, isso volta para discussão.

**Blocked by:** 02, 03, 05, 06, 08, 09, 10

**Status:** needs-discussion (metas da gulosa e da aleatória não fecham juntas só com números; ver Notas. O ticket 12 mudou a política e chegou a 38,9% e 5,6%, ainda fora das metas)

- [x] Relatório de mil runs por política com tudo da v7 ligado, salvo ao lado da linha de base (`antes-v7.txt`)
- [x] Comparação com a linha de base: curva de derrotas, ouro parado e cartas mortas, antes e depois
- [ ] Ajustes no `Balance` até as quatro metas, com o relatório final salvo em `.scratch/v7/` (parcial: `depois-v7.txt`; fecharam 2 metas e meia de 4)
- [ ] Conferência nos Brasões I a V: a vitória da gulosa cai a cada Brasão, sem chegar a zero no V (conferido, não fecha: zera no IV e no V)
- [x] Testes que fixam números alterados atualizados
- [x] Notas no ticket: o que foi mudado, por quê, e as metas que não fecharam (se houver)

## Notas da implementação

Relatórios de mil runs por política no Brasão 0 (seeds 1 a 1000): `.scratch/v7/baseline.txt` (antes da v7), `.scratch/v7/antes-v7.txt` (ponta da `v7`, sem ajuste) e `.scratch/v7/depois-v7.txt` (com os números abaixo).

### O que mudou no `Balance`

| Número | Antes | Depois | Por quê |
| --- | --- | --- | --- |
| `runner_alarm_radius` | 8 Lotes de 64 px | 10 | Causa do pico de derrotas na rodada 3. Um arqueiro Corredor para a 5,5 de alcance da borda do castelo, que tem 2,5 de meia largura: exatamente 8 do centro, em cima do limite do alarme. As tropas que venceram o resto da Onda ficavam paradas no meio do mapa enquanto 2 arqueiros derrubavam o castelo inteiro (gulosa, seed 34, rodada 3: castelo de 1820 a zero com 3 guerreiros vivos). Com 10, as tropas voltam. |
| `traits.regenerating_per_sec` | 0,03 | 0,01 | Uma elite Regenerante da rodada 5 (595 de vida) curava 18 por segundo, mais que o dano de um esquadrão de nível 1. Com 0,01 o texto da regra continua exato ("1%"). |
| `waves.first_round_budget` | 10 | 9 | Rodada 1 com 4 guerreiros contra os 3 do Quartel inicial, em vez de 5. |
| `waves.early_growth` | 1,30 | 1,32 | Devolve o orçamento da rodada 7 em diante ao que era (47,6 contra 48,3): só as rodadas 1 a 6 ficam um pouco mais leves. |

O `runner_alarm_radius` não está na lista do ticket (não é Onda, preço nem Traço), mas é número do `Balance`, nenhuma regra mudou, e sem ele nenhuma curva de Onda tira as derrotas das rodadas 3 e 4. Está no mesmo commit dos outros números; se a decisão for tratar como bug da IA em ticket próprio, basta voltar esse número.

Testes atualizados: os de orçamento em `src/rounds/waves.rs` (valores novos da curva). GDD: Regenerante passa de 3% para 1%.

### Antes e depois (Brasão 0, mil runs)

| Política | Linha de base | Antes (v7) | Depois |
| --- | --- | --- | --- |
| aleatória | 0,2% | 0,3% | 4,3% |
| gulosa | 0,5% | 0,8% | 6,6% |
| poupadora | 0,3% | 0,0% | 2,6% |

Derrotas da gulosa por rodada:

| Rodada | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 a 15 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Antes (992 derrotas) | 264 | 124 | 93 | 139 | 158 | 112 | 55 | 28 | 19 |
| Depois (934 derrotas) | 0 | 6 | 97 | 107 | 249 | 208 | 109 | 102 | 56 |

Ouro guardado pela gulosa ao Batalhar: quase nada até a rodada 7 (12 a 20), antes e depois; só quem sobrevive à rodada 10 acumula (222 na 10, 1482 na 15), porque a Mão deixa de ter onde gastar. Cartas mortas: nenhuma, antes ou depois.

### Metas

| Meta | Resultado | Fechou? |
| --- | --- | --- |
| Gulosa vence entre 40% e 60% | 6,6% | não |
| Aleatória vence menos de 5% | 4,3% (com mil runs, o intervalo vai de uns 3% a 5,6%) | sim, no limite |
| Derrotas entre as rodadas 6 e 15 | 11% das derrotas da gulosa ainda caem nas rodadas 4 e 5 (103 de 934); eram 48% nas rodadas 3 a 5 | não |
| Nenhuma rodada com mais de um terço das derrotas | a maior é a rodada 7, com 26,7% | sim |
| Nenhuma carta abaixo de um quinto da média da gulosa | média 67,5%, piso 13,5%; a menor é o Alojamento, com 26,9% | sim |
| Brasões I a V: a gulosa cai sem zerar no V | 1,0% / 1,0% / 0,7% / 0% / 0% (300 runs cada) | não |

### Por que parou aqui

As metas da gulosa e da aleatória não fecham juntas mexendo só em números. Foram 11 rodadas de ajuste com 200 runs cada.

- **A gulosa perde porque não monta exército, não porque as Ondas são grandes.** Ela joga sempre a carta mais cara que cabe, e a mais cara é o Decreto (50). Nas derrotas, o Tabuleiro típico na rodada 5 a 7 é só o Quartel inicial (3 guerreiros) com 3 a 6 Decretos. O Quartel e o Alojamento são as cartas que ela menos joga (30% e 27% das ofertas). O ouro parado é quase zero: ela gasta tudo, só gasta mal.
- **A aleatória joga tão bem quanto a gulosa, ou melhor.** Ela constrói 40% a 50% das construções oferecidas. Em todo ponto medido as duas andam juntas: curva original com alarme e regeneração corrigidos, 3,0% contra 6,5%; com `early_growth` 1,25 e `late_increment` 6, a aleatória já vai a 15%; no ponto em que a gulosa chega a 52%, a aleatória vence 74,5%.
- **O ponto em que a gulosa fecha a meta deixa o jogo trivial.** Com `first_round_budget` 8, `early_growth` 1,18, `late_increment` 4, `elite_budget_multiplier` 1,0, `elite.health` 3, `boss.health` 12, `boss_escort_share` 0,4 e regeneração 0,01 (orçamento da rodada 14 caindo de 94 para 45), a gulosa vence 52% com as derrotas espalhadas (rodada 5 com 4%, nenhuma acima de 24%). Nesse mesmo ponto, uma gulosa que só prefere construção de tropa às outras cartas (medida com um ajuste temporário na política, não entregue) vence 93%, e a aleatória 74,5%. Essa mesma variante vence 28% com a curva original e o alarme corrigido, e 33,5% no ponto entregue. Um humano, que além disso move construções, escolhe a Facção e troca a Mão, ficaria bem acima disso. Por isso esse ponto não foi aplicado.

Para fechar as metas como estão escritas seria preciso mudar a política da gulosa (por exemplo: garantir construção de tropa antes de Decreto e Poder) e só então rebalancear, ou trocar a meta de 40% a 60% por uma faixa medida numa política que monte exército. As duas saídas estão fora deste ticket.

### Runs travadas

- Antes: 3 de 3000 (aleatória, seeds 304, 339 e 403). Depois: 1 de 3000 (poupadora, seed 713). Nas amostras de 200 runs apareceu no máximo 1 por amostra.
- Todas travam nas rodadas 8 e 9, quando os monges inimigos entram. Em três delas sobram só monges inimigos (7 a 8) com as tropas aliadas vivas ao lado: os monges se curam mais rápido do que apanham, ou as tropas nem batem, e a Batalha não acaba. Na seed 403 sobram 4 monges aliados contra 4 lanceiros e 2 monges inimigos, e ninguém morre.
- É o mesmo tipo de empate que o ticket 01 achou (gulosa, seed 468: 3 monges contra 2 arqueiros). A causa não foi mexida aqui.

