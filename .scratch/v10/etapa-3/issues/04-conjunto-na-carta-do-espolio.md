# 04: O conjunto da Facção na carta do Espólio

**What to build:** antes de escolher o inimigo, o jogador vê a chance de a carta vir, o conjunto inteiro da Facção com o efeito de cada carta e quais já saíram.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão); 03 (A nova tela do Espólio)

**Bloqueio externo:** nenhum

**Encaixe:** O brilho roxo de Fusão nessas cartas é da etapa 7.

**Área de código:** ui, cards

**Status:** ready-for-agent

- [ ] Cada carta de Facção mostra "Carta da Facção" com "1 em 4", "1 em 2" ou "Certa", pela mesma função pura que decide a entrega
- [ ] O conjunto aparece inteiro, com nome, efeito curto e o tom da Raridade. O texto curto cabe em até duas linhas e fica junto da carta no catálogo, para o conjunto crescer sozinho quando as outras cartas entrarem
- [ ] Carta que já saiu no ciclo fica apagada, com "já saiu", e volta ao normal quando o ciclo recomeça
- [ ] A carta da Facção Preta e a Facção com conjunto vazio não mostram chance nem conjunto
- [ ] Demo `faction-cards`: três Facções com conjunto e uma carta já saída
- [ ] Demo `wide-spoils`: o pior caso, com 3 Traços de regra longa, Força extra e o conjunto de quatro cartas da Roxa com textos do tamanho final, sem cortar nada em 1280×720. A demo pode usar textos de exemplo para as cartas que ainda não existirem
- [ ] Cenário no `Sim`: depois de uma carta ser entregue, o conjunto da Facção a marca como já saída; quando todas saem, nenhuma fica marcada
- [ ] GDD: a parte do conjunto em "Tela do Espólio" vai para a Interface. `CLAUDE.md` lista as demos
