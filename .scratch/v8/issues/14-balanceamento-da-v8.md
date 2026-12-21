# 14: Balanceamento da v8

**What to build:** ajustar os números com o bot até as metas da spec, no Brasão 0. Regras não mudam neste ticket; se uma meta só fechar mudando regra, isso volta para discussão.

**Blocked by:** 06 (Chefes: Caçadora e Profeta), 12 (Teto de 250 inimigos), 13 (Bot joga a v8)

**Status:** done

- [x] A taxa de vitória da gulosa fica na faixa definida pelo ticket 12 da v7
- [x] Entre as runs da gulosa que vencem, a mediana de queda fica entre as rodadas 20 e 30, e menos de 1% passa da 50
- [x] Nenhuma run bate no teto de segurança e nenhuma fica travada
- [x] Nenhum Chefe derruba mais que o dobro de runs de outro
- [x] Níveis e Obras são todos comprados pelo menos às vezes, e nenhum preço deixa o ouro sobrar sem uso no Reinado
- [x] Conferência nos Brasões I a V registrada
- [x] Relatório final salvo na pasta da v8; notas no ticket com o que mudou, por quê e as metas que não fecharam
- [x] Testes e GDD com os números novos

## Notas da implementação

### Metas (Brasão 0, gulosa, mil runs, seeds 1 a 1000)

| Meta | Linha de base (13) | Resultado | Fechou? |
| --- | --- | --- | --- |
| Vitória da gulosa entre 40% e 60% | 47,6% | 47,4% | sim |
| Mediana de queda de quem vence entre 20 e 30 | 40,5 | 25 (média 26,6) | sim |
| Menos de 1% de quem vence passa da 50 | 44,7% | 0% (a mais longa cai na 49) | sim |
| Nenhuma run no teto de segurança nem travada | 78 no teto | 0 e 0, em todas as políticas e Brasões | sim |
| Nenhum Chefe derruba mais que o dobro de outro | 6,3% contra 0,5% por chegada (12×) | 16,4% / 11,3% / 9,7% / 10,5% na mesma faixa: 1,7× | sim, com pouca folga |
| Níveis e Obras comprados às vezes | todos | Nível 55,8% das runs, Muralhas 37,0%, Torreão 45,4%, Segunda Reserva 36,2%, Corte 25,9% | sim |
| Ouro não sobra no Reinado | mediana 11, média 57,7 milhões | mediana 9, média 2.186 | sim, ver abaixo |
| Aleatória abaixo de 5% (ticket 12 da v7) | 4,3% | 3,2% | sim |

Relatórios: `.scratch/v8/relatorio-final.txt` (as três políticas), `relatorio-final-outras-seeds.txt` (gulosa, seeds 1001 a 2000: vitória 49,9%, mediana 25, 0% além da 50) e `brasao-1.txt` a `brasao-5.txt`.

As derrotas sem Vitória ficam quase todas entre as rodadas 5 e 15, com 24% delas na 10. As rodadas 1 a 14 não mudaram de número.

### O que mudou no `Balance`

| Número | Antes | Depois | Por quê |
| --- | --- | --- | --- |
| `constructions.raising` | 100, +50 por nível | 100, ×1,35 por nível (`price_growth`): 100, 135, 180, 245, 330, 450 | O ganho é composto (×1,25) e o preço era reto. Começa perto do 100, 150, 200 aprovado. |
| `works.walls` | 80, +40 | 80, ×1,4: 80, 110, 155, 220, 305 | A mesma razão. |
| `works.keep` | 120, +60 | 120, ×1,4: 120, 170, 235, 330, 460 | A mesma razão. |
| `waves.reign_budget_growth` | 1,12 | 1,08 | O orçamento também paga ouro: crescer pelo orçamento alimentava a economia. |
| `waves.reign_health_growth` | 1,08 | 1,1 | Vida não paga ouro. |
| `waves.reign_health_acceleration` | não existia | 0,1 | O expoente passa de n para n × (1 + 0,1n). Ver "Curva do Reinado". |
| Conquistador, vida e dano | 25× e 3× | 18× e 2,2× | Derrubava demais. |
| Guardião, vida e dano | 20× e 4× | 14× e 2,2× | Derrubava demais. |
| Caçadora, vida e dano | 35× e 4× | 110× e 10× | Quase não derrubava. |
| Profeta, vida | 28× | 100× | Quase não derrubava. |
| Reforços do Profeta | 6 a cada 12 s, 5 vezes | 8 a cada 10 s, 6 vezes | Morria antes de chamar. |

Os preços compostos passam por `CompoundPrice` (`src/economy/mod.rs`), que arredonda para múltiplos de 5 e satura.

### Curva do Reinado

- Só mudar os preços não bastou: com nível a ×1,5 e a curva antiga, 27% de quem vence ainda passava da 50 (200 runs). O que dispara é a pilha de Decretos: a Mão trocada custa só +10 por troca e o Decreto custa 35, então uma run da rodada 50 tinha 500 Espólios de guerra e 300 Fúrias. O ouro e a força se multiplicam entre si.
- Com vida em crescimento composto simples (1,08/1,2), as runs se dividiam: metade caía até a 24 e uns 10% disparavam e só caíam depois da 60. Não havia taxa que servisse às duas pontas.
- Com aceleração, a vida sobe ×1,11 na 16, ×2 na 20, ×6,7 na 25 e ×36 na 30. O começo fica parecido com o de antes e a parede chega aos poucos.
- Com orçamento a 1,08 o teto de 250 inimigos só pesa nas runs mais longas.

### Como os Chefes foram comparados

O relatório ganhou "Quedas por chegada em cada faixa de rodadas". Cada chegada conta na faixa de 5 rodadas em que o Chefe apareceu, e a queda conta para essa chegada, mesmo que venha numa revanche. A linha "mesma faixa" é a média das taxas de cada faixa, com o mesmo peso para os quatro (o total de chegadas na faixa).

| Mesma faixa, gulosa | Conquistador | Guardião | Caçadora | Profeta | Maior ÷ menor |
| --- | --- | --- | --- | --- | --- |
| Seeds 1 a 1000 | 16,4% | 11,3% | 9,7% | 10,5% | 1,7 |
| Seeds 1001 a 2000 | 16,0% | 14,7% | 9,3% | 8,2% | 1,96 |

- Com cerca de 350 chegadas por Chefe, cada taxa oscila uns 2 pontos, então a meta passa por pouco.
- A diferença muda de sinal: na 15 a Caçadora é a que mais derruba (11,7% contra 6,4% do Conquistador), e da 25 à 34 são o Conquistador e o Guardião (perto de 30%). Eles batem no castelo, que não cresce com a rodada. Igualar também por faixa pediria mudar regra.
- **Reino fraco sofre mais com a Caçadora e o Profeta.** Na aleatória, que chega à 15 em 6% das runs, eles derrubam 12 de 15 e 14 de 20, contra 2 de 14 e 4 de 15 dos outros dois. É o ponto a olhar jogando.

### Ouro no Reinado

A mediana é 9, mas a média sobe da rodada 35 em diante. É o limite de 200 jogadas do bot por Planejamento: com 2.000 jogadas (320 runs, só para medir), a média do Reinado cai de 2.186 para 24, a mediana de queda continua 25 e a run mais longa cai na 46.

### Brasões (gulosa, 400 runs cada)

| Brasão | I | II | III | IV | V |
| --- | --- | --- | --- | --- | --- |
| Vitória | 32,8% | 24,8% | 8,0% | 4,8% | 3,8% |
| Mediana de queda de quem vence | 24 | 24 | 24,5 | 30 | 25 |

Cai a cada Brasão sem zerar. Nenhuma run passou da 50, travou ou bateu no teto. Do III em diante são poucas vitórias (32, 19 e 15) para ler a taxa por Chefe.

### Limites numéricos

- No nível 255 a construção recusa subir e não cobra (`RaiseRefusal::Topped`, "Já está no nível máximo").
- O ouro satura no limite do `u32` em todas as entradas: abates, Espólio, Baú de ouro, Juros e as estatísticas da run.

### Desempenho do bot

- `SpatialGrid` com o hash rápido do Bevy no lugar do SipHash: de 388 s para 277 s de CPU em 80 runs da gulosa (−29%).
- `close_pairs` descarta o par repetido antes da busca binária: 240 s (−38% no total). O relatório saiu idêntico, byte a byte, nos dois passos.
- Mil runs da gulosa levam uns 5 minutos com 8 threads.

### Revisão da v8

Regras que mudaram, sem mexer em nenhum número:

- **Explosão da flecha da Caçadora**: o dano nas tropas vizinhas agora segue o mesmo caminho do alvo principal. Passa pelo bloqueio e pelas reduções, gasta o Escudo antes da vida e a quebra do Escudo dispara a Retribuição. Antes ia direto na vida.
- **Escolhas pendentes**: Aprimoramento e Especialização são recusados enquanto houver uma escolha anterior na ordem Traço, Decreto, Aprimoramento, Especialização.

Conferência com mil runs da gulosa, Brasão 0, seeds 1 a 1000 (`.scratch/v8/relatorio-revisao.txt`):

| Meta | Antes | Depois da revisão | Fechou? |
| --- | --- | --- | --- |
| Vitória da gulosa entre 40% e 60% | 47,4% | 47,9% | sim |
| Mediana de queda de quem vence entre 20 e 30 | 25 (média 26,6) | 25 (média 26,2) | sim |
| Menos de 1% de quem vence passa da 50 | 0% (maior 49) | 0% (maior 49) | sim |
| Nenhuma run no teto de segurança nem travada | 0 e 0 | 0 e 0 | sim |
| Nenhum Chefe derruba mais que o dobro de outro, na mesma faixa | 16,4% / 11,3% / 9,7% / 10,5%: 1,7× | 15,5% / 15,9% / 9,5% / 11,1%: 1,68× | sim, com pouca folga |
| Níveis e Obras comprados às vezes | Nível 55,8%, Muralhas 37,0%, Torreão 45,4%, Segunda Reserva 36,2%, Corte 25,9% | 55,9%, 37,8%, 46,0%, 35,6%, 26,0% | sim |
| Ouro não sobra no Reinado | mediana 9, média 2.186 | mediana 8, média 1.167,5 | sim |

A ordem dos Chefes é Conquistador, Guardião, Caçadora e Profeta. A Caçadora ficou dentro da faixa, então os números dela não mudaram. A aleatória, também com mil runs, vence 3,3% (antes 3,2%; meta abaixo de 5%), sem run travada nem no teto.
