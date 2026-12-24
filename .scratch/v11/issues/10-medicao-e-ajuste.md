# 10: Medição e ajuste dos números

**What to build:** os números dos Poderes conferidos com o bot e ajustados, para eles valerem no Reinado sem decidirem a run sozinhos.

**Blocked by:** 05, 06, 07, 08 e 09 (os marcos de cada Poder)

**Área de código:** bot, core, documentação

**Status:** done

- [x] O relatório mostra a vitória das runs que chegaram a cada marco, por Poder
- [x] 1.000 runs por política com as mesmas seeds da base, em `.scratch/v11/relatorio-final.txt`
- [ ] Vitória por política dentro das faixas da v10
- [ ] Nenhum Poder sozinho muda a vitória da gulosa em mais de 15 pontos
- [x] No máximo 10% das runs que venceram passam da rodada 50
- [x] O golpe do Esquadrão mais forte no dia 34 é medido e entra no lugar da estimativa de 900 da spec
- [x] Se um número mudar, mudam juntos a carta, o GDD e a spec, e a medição é repetida
- [x] A demo `horde` em release, com Explosão e Incêndio de 20 cópias, mantém o FPS de antes, com os dois valores anotados aqui
- [x] Tabela "Dificuldade" do GDD e `CLAUDE.md` atualizados

## Notas para quem implementa

- O bot raramente junta 20 cópias de um Poder. Se houver poucas runs num marco, dizer isso no relatório em vez de tirar conclusão delas; para medir um Poder sozinho, começar a run já com as cópias dele.

## Notas da implementação

Nenhum número dos Poderes mudou. Ficam em `[ ]` a faixa da aleatória e o limite de 15 pontos por Poder, pelos motivos abaixo.

| Política | Faixa | Base | Final | Além da rodada 50, base | Final | Maior rodada, base e final |
|---|---|---|---|---|---|---|
| Aleatória | 1% a 5% | 4,9% | 5,6% | 0% | 0% | 33 e 37 |
| Gulosa | 38% a 48% | 43,0% | 46,5% | 2,8% | 2,6% | 93 e 91 |
| Poupadora | 25% a 35% | 26,0% | 29,7% | 6,9% | 4,4% | 67 e 74 |

- **Aleatória fora por 0,6 ponto.** Em 4.000 runs ela dá 5,8% e as regras antigas dos Poderes davam 5,2%. Com todos os Poderes presos ao mínimo, 5,1%. Com os múltiplos em 60%, 5,5% em 4.000 runs e 4,7% nas seeds 1 a 1000: passaria no relatório por sorte das seeds, então não foi adotado. Trazê-la para baixo de 5% pede mexer fora dos Poderes ou alargar a faixa.
- **Poder sozinho**: tabelas em `.scratch/v11/poderes-sozinhos.txt`. Pago pelo preço normal, só a Cura divina encosta no limite (−15,2 em 1.000 runs, margem de uns 4; antes da v11 já dava −12,8). Com 1 cópia grátis, todos ficam entre −3,0 e +7,0 em 200 runs. Com 5 ou 20 cópias grátis vários passam de 15, mas aí a medida inclui o presente de 200 ou 800 de ouro.
- **Vendaval com 5 cópias destoa**: +45,0 pontos com o presente, contra +26,5 da Chuva, porque fere o campo inteiro. O dano igual ao da Chuva é regra aprovada pelo jogador, então a decisão fica para ele. Na run comum, 1 em 1.000 chega lá antes do primeiro Chefe.
- **Marcos**: até o primeiro Chefe cair, só 5 cópias da Chuva (57 runs da gulosa, 94,7% de vitória) e do Grito (47, 91,5%) têm 30 runs ou mais. Quem chega a 10 ou 20 quase sempre já venceu, então a medição não diz quanto esses marcos valem.
- **Golpe no dia 34**: mediana de 1.014 na gulosa (135 runs) e 731 na poupadora (140). A spec usa o primeiro. O bot mede o golpe de referência, que inclui as Torres.
- **Força sem teto**: até 1.422 cópias da Chuva na gulosa, e nenhuma run chega à rodada 100.
- **Exaustão**: subiu de 14 para 42 Batalhas na gulosa, em cerca de 18 mil. A causa não foi investigada.
- **Fila de reações**: na `horde` com 20 cópias de Explosão e de Incêndio, com ou sem 3 cópias da Morte explosiva, no máximo 21 das 256 vagas ficam ocupadas e nada se perde.

**FPS da `horde`** em release, Apple M2, com nada mais rodando, 3 vezes cada, alternadas:

| Cena | Média de FPS na luta | Mediana | FPS nos primeiros 5 s |
|---|---|---|---|
| Antes (merge do ticket 01) | 277, 219, 200 | 219 | 233, 185, 188 |
| Agora, com os Poderes de 20 cópias | 308, 248, 251 | 251 | 295, 236, 243 |
| Agora, sem usar os Poderes | 198, 220, 215 | 215 | 182, 184, 184 |

- Com os Poderes sobe porque eles matam a Onda em 8 s, em vez de 21. Com a Força extra dos inimigos 10 vezes maior, para eles durarem, os primeiros 5 s dão 197, 214 e 214, contra 174, 195 e 196 antes. O pior quadro fica entre 27 e 48 ms em todas as cenas.
- A demo agora usa um par de Poderes por segundo, conta o FPS só durante a Batalha e, se ela acabar cedo, captura e fecha.
