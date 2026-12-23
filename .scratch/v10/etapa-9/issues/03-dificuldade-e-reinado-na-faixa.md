# 03: Dificuldade e Reinado na faixa da v9

**What to build:** ajustar os números até a v10 inteira ficar tão difícil quanto a v9 e o Reinado ainda acabar um dia.

**Blocked by:** 01 (Linha de base da v10 e origem de cada desvio), 02 (Selos, Pactos e Presságios sem resposta certa)

**Bloqueio externo:** nenhum

**Área de código:** `core` (balance), `cards`, `buildings`, `board`; em último caso, `rounds` (Ondas).

**Status:** done

- [x] Vitória com 1.000 runs por política, Brasão 0: aleatória 1% a 5%, gulosa 38% a 48%, poupadora 25% a 35%
- [x] Em cada política, no máximo 10% das runs vencedoras passam do dia 50, e nenhuma chega ao 100
- [x] Os ajustes seguem a ordem: preço, chance e peso de sorteio do conteúdo novo; números dos efeitos novos; por último as Ondas, começando pelas do Reinado
- [x] As Ondas só mudam se as notas mostrarem que os dois primeiros passos não bastaram
- [x] Cartas antigas, Chefes, Traços, Relíquias e Brasões não mudam de número
- [x] Nenhum ajuste cria teto nas cartas que o ADR 0002 protege. Se o Reinado ficar longo demais, crescem as Ondas dele, não um limite na carta
- [x] As notas têm uma linha por ajuste: o número antigo, o novo, o desvio do ticket 01 que ele corrige e o efeito medido
- [x] Se um Selo, Pacto ou Presságio mudar aqui, ou se a vitória da gulosa andar mais de 5 pontos, os afetados são medidos de novo como no ticket 02 e continuam dentro dos 15 pontos
- [x] Teste que fixava um número copiado do balanceamento passa a ler de lá
- [x] O GDD mostra os números novos; `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando

## Observações

- Se a medição do ticket 01 e os ajustes do 02 já deixarem tudo na faixa, não invente ajuste: meça uma vez, registre e feche.
- Para tentar um número, use 200 a 400 runs só da política fora da faixa. As 1.000 runs das três políticas ficam para o valor escolhido.
- O relatório oficial do fim sai no ticket 08, depois do que as pessoas acharem.

## Notas

- **Resultado** (1.000 runs por política, seeds 1 a 1000, Brasão 0):

| Política | v9 | Antes do ajuste | Final | Meta | Vencedoras além do dia 50 | Maior rodada |
|---|---|---|---|---|---|---|
| Aleatória | 3,2% | 20,0% | 4,8% | 1% a 5% | 0 | 36 |
| Gulosa | 42,8% | 58,2% | 42,6% | 38% a 48% | 7 (1,6%) | 64 |
| Poupadora | 29,8% | 37,8% | 25,2% | 25% a 35% | 13 (5,2%) | 66 |

- A aleatória fica perto do teto da faixa e a poupadora, perto do piso. As duas puxam para lados opostos: Ondas mais fortes tiram a poupadora da faixa antes de mexer muito na aleatória.

**Um ajuste por linha**

| Passo | Número | Antes | Agora | Desvio que corrige | Efeito medido |
|---|---|---|---|---|---|
| 1 | Chance da Arca de 1, 3 e 5 níveis | 60%, 30%, 10% | 90%, 8%, 2% | Vitória das três políticas | Com 400 runs: gulosa 56,5% para 54,5%, poupadora 41,8% para 39,0%, aleatória 21,0% para 18,0% |
| 2 | Primogênitos | ×2 e ÷2 | ×1,2 e ÷4 | Vitória da aleatória | Os quatro juntos, já com as Ondas novas: 5,7% para 4,8% desde o primeiro corte deles |
| 2 | Febre do ouro | a cada 20%, +100% | a cada 30%, +50% | idem | idem |
| 2 | Maré | +50% e −25% | +30% e −30% | idem | idem |
| 2 | Reino pequeno | 50% do preço | 60% | idem | idem |
| 3 | Pontos a mais por rodada depois da 7 | +8 | +11 | Vitória da gulosa, que ainda estava em 54,5% | Com os dois números: gulosa 41,0%, poupadora 27,2%, aleatória 4,8% (400 runs) |
| 3 | Vida dos inimigos por rodada | +6% | +8,5% | idem | idem |
| 3 | Aceleração da vida no Reinado | 0,10 | 0,13 | Vencedoras além do dia 50 e runs no 100 | Poupadora 17,4% para 1,8%, gulosa 10,4% para 1,2% (400 runs) |

- **Por que as Ondas mudaram.** Nos dois primeiros passos não havia mais o que tirar. Selos, Terrenos, Plantas e cartas novas não mexem na vitória (ticket 01), e a Arca com quase só 1 nível ainda deixa a gulosa em 54,5%. Zerar a Arca bastaria para a gulosa, mas acabaria com ela.
- **Por que as do Reinado.** O Reinado longo vem das cartas de Facção. Na poupadora, já com as Ondas novas até o primeiro Chefe, 17,4% das vencedoras passavam do dia 50. Tentado antes, com 400 runs cada:
  - chance das cartas pela metade: 13,3%;
  - preço das raras em dobro: 13,9%;
  - Moenda e Celeiro sem efeito: 20,2%;
  - Décimo golpe e Vira-casaca sem efeito: 15,7%;
  - Obras de segundo grau fora do jogo, na linha de base: 19,2%.
- **Tentativas descartadas nas Ondas**, com 400 runs: orçamento geral +15% deixa a gulosa em 44,5%, mas derruba a poupadora para 22,8%; elite com orçamento +20% e geral +5% deixa a gulosa em 43,5%; só o aumento por rodada (+13) deixa a aleatória em 7,8%; só a vida (+10%) a deixa em 5,8%.
- **Medidos de novo**: a vitória da gulosa andou mais de 5 pontos, por isso a rodada de forçados do ticket 02 foi feita toda depois das Ondas e da Arca novas.
- **Outra faixa de seeds**: a aleatória dá 4,8% também nas seeds 1001 a 2000.
