# 11: Exaustão

**What to build:** toda Batalha termina. Depois de 90 s de luta, a cura para, e tropas e inimigos perdem vida cada vez mais rápido, menos o Chefe, com um aviso na tela.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Começa 90 s de tempo de jogo depois do Grito, em qualquer rodada, e acompanha a velocidade da Batalha
- [ ] Cura e geração de Escudo param nos dois lados
- [ ] O dano é uma fração da vida máxima por segundo, cresce com o tempo e ignora Escudo e reduções; o Chefe não perde vida
- [ ] Mortes por Exaustão não têm autor, não pagam ouro e não disparam explosões nem retornos
- [ ] Se todos caírem ao mesmo tempo, a Batalha termina com um resultado definido e testado
- [ ] Uma luta só com monges dos dois lados termina no `Sim`, e as seeds travadas do ticket 11 da v7 também
- [ ] Aviso na tela quando começa; captura; GDD atualizado
