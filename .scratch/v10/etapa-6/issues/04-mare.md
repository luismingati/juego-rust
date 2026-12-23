# 04: Maré e o fator de cadência das tropas

**What to build:** com a Maré, a partir do Grito as tropas alternam 10 s com +50% de cadência e 10 s com −25%, até o fim da Batalha. O topo da tela mostra a fase, para o jogador guardar os Poderes para a hora certa.

**Blocked by:** 01 (O Presságio na fila e a primeira Mão que espera); 03 (O Presságio no topo da tela e na tela final)

**Bloqueio externo:** nenhum

**Área de código:** units, ui, core, debug

**Status:** done

- [x] Existe um fator de cadência único para todas as tropas do jogador, no ponto em que a Sede de sangue já acelera, com os dois sinais (acelerar e atrasar). Torres, castelo e inimigos ficam de fora
- [x] O fator se soma à Sede de sangue e às Doutrinas de cadência; sem Presságio, nada muda
- [x] Função pura da fase da Maré a partir dos segundos de luta: sobe em 0–10 s, desce em 10–20 s e repete, com testes nas trocas
- [x] O relógio é o tempo de luta depois do Grito, o mesmo da Exaustão; não anda na Formação nem na Pausa e continua na Exaustão
- [x] Cenários no `Sim`: uma tropa ataca mais vezes na fase alta e menos na baixa do que sem Presságio; uma Torre ataca igual; a Batalha seguinte começa de novo na fase alta
- [x] O topo mostra a fase atual e quantos segundos faltam para a troca
- [x] Demo `omen-hud` mostra o aviso da Maré numa Batalha
- [x] Maré ligada no sorteio, com os números no `Balance`, e a linha dela no GDD definitivo

## Notas para quem implementa

- A função que acelera a recarga hoje só recebe valores positivos. A guarda para recarga já zerada precisa valer também no atraso, para não segurar um golpe pronto.

## Notas

- A cadência das tropas passa por `omen_cadence`, em `src/units/tempo.rs`. A fase baixa atrasa a recarga, mas não segura um golpe que já está pronto.
- GDD e glossário fechados no fim da etapa. As frases do `CLAUDE.md` estão em `.scratch/v10/demos/`, e o coordenador as junta no fim da v10.
