# 04: Brasões

**What to build:** no Conselho, o jogador escolhe o Brasão, de 0 até o maior liberado. Cada Brasão soma uma regra adversa às anteriores (spec), mostradas no Conselho. Vencer no Brasão N libera o N+1. O Brasão aparece no HUD e na tela de fim, e entra no desempenho do Tributo.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] `crest_rules(level)` puro e cumulativo, testado
- [ ] Os 5 modificadores da spec aplicados aos sistemas existentes, cada um com teste no `Sim`
- [ ] Vitória grava o maior Brasão vencido; o Conselho só permite escolher até o liberado
- [ ] Brasão no HUD e na tela de fim
- [ ] Brasão incluído no desempenho do Tributo (se o ticket 03 já estiver na `main`; senão deixar o valor disponível)
