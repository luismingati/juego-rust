# 07: Reino pequeno

**What to build:** com Reino pequeno, o Tabuleiro fica em 3×3 até o fim da run, "Expandir território" não aparece em lugar nenhum e os níveis pagos custam metade.

**Blocked by:** 01 (O Presságio na fila e a primeira Mão que espera)

**Bloqueio externo:** nenhum

**Encaixe:** Os Terrenos (etapa 2) e o Pacto de expansão (etapa 4) ficam no ticket 12.

**Área de código:** board, cards, rounds, bot

**Status:** done

- [x] "O Tabuleiro pode expandir?" tem uma resposta só, usada pela Mão, pelos prêmios do Espólio e por qualquer expansão grátis, e com Reino pequeno ela é sempre não
- [x] Cenário no `Sim`: "Expandir território" não aparece em cem Mãos nem como prêmio, e o Tabuleiro continua 3×3
- [x] O preço do nível pago cai pela metade, arredondado para cima, numa única função usada pelo painel, pela cobrança e pelo bot
- [x] O preço de carta, Obra, mudança de Lote e troca de Mão não muda
- [x] Cenário no `Sim`: subir do nível 3 para o 4 cobra metade, e o painel mostra o mesmo número
- [x] Uma opção do Espólio que daria a expansão sorteia outro prêmio do mesmo tamanho
- [x] Reino pequeno ligado no sorteio (continua pedindo o marco do Perfil), com a fração no `Balance`, e a linha dele no GDD definitivo

## Notas

- O fechamento fica no próprio `Board` (`sealed`), então toda expansão, atual ou futura, passa pela mesma resposta.
- GDD e glossário fechados no fim da etapa. As frases do `CLAUDE.md` estão em `.scratch/v10/demos/`, e o coordenador as junta no fim da v10.
