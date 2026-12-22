# 16: Balanceamento da v9

**What to build:** medir a v9 com o bot contra a linha de base da v8 e ajustar só o conteúdo novo. Ondas, Chefes, Traços, Relíquias, Brasões, Tributo e as cartas antigas não mudam de número.

**Blocked by:** 00 a 15 (todos os tickets da v9)

**Status:** done

- [x] `.scratch/v9/baseline.txt` salvo com o relatório das três políticas antes de qualquer ajuste, com 1000 runs e Brasão 0
- [x] Comparação com `.scratch/v8/relatorio-final.txt` registrada nas notas: taxa de vitória, rodada final e ouro parado no Reinado
- [x] Ajustes só em preço, Raridade, peso de sorteio e números de Doutrinas, Ápices, Fusões novas e das sete cartas novas
- [x] Nenhum ajuste cria teto de valor nas cartas que multiplicam, copiam ou crescem (ADR 0002)
- [x] Nenhuma Doutrina com taxa de escolha da política aleatória muito distante de 50% sem explicação nas notas
- [x] A taxa de vitória da gulosa fica na faixa da v8, com a diferença registrada; se ficar fora, as notas dizem qual conteúdo novo puxou
- [x] `.scratch/v9/relatorio-final.txt` salvo com o relatório depois dos ajustes; uma conferência com outras seeds registrada
- [x] Uma rodada com Brasão V confere que o conteúdo novo não quebra a dificuldade mais alta
- [ ] A demo `horde` continua dentro do FPS da v8 (não medido: ambiente sem placa de vídeo)
- [x] `CLAUDE.md` aponta as linhas de base e o relatório final da v9; versão do jogo atualizada

## Notas da implementação

**Nenhum número mudou.** O conteúdo novo ficou na faixa da v8 com os valores de primeira estimativa, então `relatorio-final.txt` é igual a `baseline.txt` (o bot é determinístico e o código é o mesmo). O critério do FPS da `horde` fica aberto: aqui só há renderização por software, e a média não serve para comparar com a v8. Falta rodar `JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_DEMO=horde cargo run --release` numa máquina com placa de vídeo.

### Comparação com a v8 (Brasão 0, mil runs, seeds 1 a 1000)

| | Aleatória v8 → v9 | Gulosa v8 → v9 | Poupadora v8 → v9 |
| --- | --- | --- | --- |
| Vitória | 3,2% → 3,2% | 47,4% → 42,8% | 33,7% → 29,8% |
| Rodada final, todas (média / mediana) | 9,1 / 9 → 8,9 / 8 | 17,6 / 15 → 17,8 / 13 | 15,9 / 10 → 15,7 / 10 |
| Rodada final, quem venceu (média / mediana / maior) | 20,4 / 20 / 30 → 20,6 / 19 / 30 | 26,6 / 25 / 49 → 28,9 / 28 / 79 | 30,6 / 30 / 50 → 32,6 / 30,5 / 67 |
| Passaram da rodada 50 | 0 → 0 | 0 → 14 (3,3% de quem venceu) | 0 → 17 (5,7%) |
| Ouro parado no Reinado (média / mediana) | 279 / 67 → 369 / 101,5 | 2.186 / 9 → 16.726 / 9 | 2.640 / 436 → 10.328 / 441 |

- **Outras seeds** (`relatorio-final-outras-seeds.txt`, gulosa, 1001 a 2000): vitória 47,9%, mediana 27 (v8: 49,9% e 25). Juntando as 2000 seeds, a v9 vence 45,4% contra 48,6% da v8: dentro da faixa de 40% a 60%, uns 3 pontos abaixo, com margem de erro de 1,6.
- **O que puxa para baixo**: a diferença aparece antes da rodada 10. A hipótese é que as sete cartas novas, todas Raras de 60 de ouro, tomam o lugar de cartas que ajudam na hora. Com os preços menores (as que crescem a 45, Cópia régia, Arsenal, Espelho e Grande obra a 50), 2000 runs venceram 46,9%: 1,5 ponto a mais, dentro da margem de erro. Não justificou mexer nos preços.
- **Reinados mais longos**: a cauda acima da rodada 50 vem das cartas que multiplicam, copiam e crescem, que não têm teto por decisão (ADR 0002). Nenhuma run travou nem bateu no teto de segurança.
- **Chefes, na mesma faixa** (gulosa): 11,6% / 11,4% / 13,9% / 9,5%, 1,5× entre o maior e o menor.

### Doutrinas

A aleatória quase não chega ao nível 5 (65 escolhas em mil runs), então a taxa por Doutrina dela é ruído: o sorteio é de 50%, e os desvios vêm de amostras de 1 a 10. Para comparar de verdade, uma versão descartável do bot fez a gulosa sortear a Doutrina em 2000 runs (`gulosa-doutrina-sorteada.txt`; vitória 46,0%). Rodada final média de quem escolheu cada uma:

| Par | Primeira | Segunda |
| --- | --- | --- |
| Brasa / Fornalha | 28,9 ± 1,4 | 27,0 ± 1,0 |
| Ricochete / Ponta pesada | 29,6 ± 1,7 | 29,4 ± 2,4 |
| Cabeça a prêmio / Abate limpo | 30,2 ± 2,3 | 26,9 ± 1,6 |
| Parede / Contragolpe | 25,7 ± 0,7 | 25,0 ± 0,8 |
| Sede / Último fôlego | 26,2 ± 1,0 | 26,6 ± 0,9 |
| Provocação / Juramento | 27,1 ± 0,8 | 24,7 ± 0,9 |
| Falange / Estocada | 28,7 ± 1,5 | 31,0 ± 2,2 |
| Nova carga / Impacto | 31,4 ± 1,6 | 28,3 ± 1,6 |
| Emboscada / Rastro | 35,1 ± 1,6 | 32,7 ± 1,2 |

Nenhum par se separa além de duas margens de erro. O mais próximo disso é Provocação contra Juramento. As do Monastério tiveram de 5 a 9 escolhas cada, e as da Torre não apareceram, porque a gulosa só sobe construções que treinam tropas: **as Doutrinas da Torre e do Monastério ficaram sem medida de força**.

### Brasão V

400 runs da gulosa (`brasao-5.txt`): vitória 3,0% (v8: 3,8%), mediana de quem vence 29,5, nenhuma run travada.

### Defeito achado pela medição

Com muitas cópias da Grande obra, o alcance das Torres cresce sem limite e a busca de alvos varria milhões de células vazias: na seed 17 da gulosa, da rodada 54 em diante cada Planejamento e cada Batalha tomavam de 3 a 17 s de processamento, cada vez mais. A busca agora só percorre as células onde há unidades, com o mesmo resultado. A correção entrou antes da linha de base.
