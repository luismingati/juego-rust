# 08: Primogênitos

**What to build:** de cada tipo de construção de tropa, a de maior nível gera o Esquadrão em dobro, e as outras geram metade. O Tabuleiro e a Ficha mostram quais são as primogênitas.

**Blocked by:** 01 (O Presságio na fila e a primeira Mão que espera)

**Bloqueio externo:** etapa 5, 02 (A construção mais antiga)

**Área de código:** board, units, ui

**Status:** done

- [x] O desempate usa a ordem de construção criada no ticket da etapa 5
- [x] Função pura das primogênitas: uma por tipo que gera tropas, a de maior nível; no empate, a mais antiga. Uma construção sozinha do tipo é a primogênita. Alojamento, Mercado e Torre ficam de fora
- [x] Função pura do tamanho: dobro para a primogênita e metade arredondada para cima para as outras, depois dos bônus de tropa, no mesmo ponto da Cidadela e antes do corte do teto de tropas vivas
- [x] Cenários no `Sim`: três Quartéis de níveis diferentes geram dobro, metade e metade; no empate vale o mais antigo, também depois de mudar de Lote; subir outro acima troca a primogênita na Batalha seguinte; soma com a Cidadela; o teto continua valendo
- [x] Cada primogênita tem uma marca no Tabuleiro no Planejamento, e a Ficha mostra o total de Tropas já com o dobro ou a metade, citando o Presságio
- [x] Primogênitos ligado no sorteio e a linha dele no GDD definitivo

## Notas para quem implementa

- O nível que conta é o pago. A Guarnição da etapa 2 muda só o nível de luta e não troca a primogênita.

## Notas

- A Ficha mostra a linha "Total de tropas", citando o Presságio. A marca no Tabuleiro é uma fita azul com "×2".
- GDD e glossário fechados no fim da etapa. As frases do `CLAUDE.md` estão em `.scratch/v10/demos/`, e o coordenador as junta no fim da v10.
