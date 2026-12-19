# 04: Brasões

**What to build:** no Conselho, o jogador escolhe o Brasão, de 0 até o maior liberado. Cada Brasão soma uma regra adversa às anteriores (spec), mostradas no Conselho. Vencer no Brasão N libera o N+1. O Brasão aparece no HUD e na tela de fim, e entra no desempenho do Tributo.

**Blocked by:** 01

**Status:** done

- [x] `crest_rules(level)` puro e cumulativo, testado
- [x] Os 5 modificadores da spec aplicados aos sistemas existentes, cada um com teste no `Sim`
- [x] Vitória grava o maior Brasão vencido; o Conselho só permite escolher até o liberado
- [x] Brasão no HUD e na tela de fim
- [x] Brasão incluído no desempenho do Tributo (se o ticket 03 já estiver na `main`; senão deixar o valor disponível)
