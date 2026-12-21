# 11: Exaustão

**What to build:** toda Batalha termina. Depois de 90 s de luta, a cura para, e tropas e inimigos perdem vida cada vez mais rápido, menos o Chefe, com um aviso na tela.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Começa 90 s de tempo de jogo depois do Grito, em qualquer rodada, e acompanha a velocidade da Batalha
- [x] Cura e geração de Escudo param nos dois lados
- [x] O dano é uma fração da vida máxima por segundo, cresce com o tempo e ignora Escudo e reduções; o Chefe não perde vida
- [x] Mortes por Exaustão não têm autor, não pagam ouro e não disparam explosões nem retornos
- [x] Se todos caírem ao mesmo tempo, a Batalha termina com um resultado definido e testado
- [x] Uma luta só com monges dos dois lados termina no `Sim`, e as seeds travadas do ticket 11 da v7 também
- [x] Aviso na tela quando começa; captura; GDD atualizado

## Notas da implementação

- Regra em `src/units/exhaustion.rs`, aviso em `src/units/exhaustion_view.rs`, números em `Balance::exhaustion` (`start_secs` 90, `first_drain` 1%, `drain_growth` +0,5 ponto por segundo). A perda sai em um golpe por segundo de jogo, para os números de dano ficarem legíveis; uma unidade de vida cheia cai em menos de 20 s.
- `TroopHealing::halted` desliga cura e geração de Escudo nos dois lados. Cura nova que passe por `reaches`/`mend` já respeita; cura que mexa direto em `Health` precisa olhar esse campo, como faz o Traço Regenerante.
- Quem cai de Exaustão sai do campo antes da limpeza de mortos e gera `UnitWithered` em vez de `UnitDied` e `EnemyKilled`. Por isso também não conta no Pacto de sangue nem no total de inimigos abatidos da run. Mortes em combate durante a Exaustão seguem as regras de sempre.
- Queda simultânea: a Onda conta como eliminada (`WaveDefeated`), sem Vazamento, que já era a regra de `battle_outcome`.
- Seeds da v7: o teste do bot joga aleatória 304, 339 e 403 com os números de antes do ticket 11 e poupadora 713 com os atuais. Com a Exaustão desligada, 304 e 403 ainda travam; 339 e 713 já não travavam neste código. Com ela ligada, as quatro terminam.
- Bot, 300 runs por política (seeds 1 a 300, Brasão 0, medido antes do merge dos tickets 01 e 08): nenhuma travada; vitórias 5,0% aleatória, 7,0% gulosa, 4,3% poupadora.
- Demo de captura: `JUEGO_DEMO=exhaustion`.
- Para outros tickets: a mensagem `ExhaustionBegan` sai uma vez por Batalha (serve ao relatório do bot) e `exhaustion::has_begun` ou `TroopHealing::halted` dizem se os reforços do Profeta devem parar. O Chefe é reconhecido por `EnemySpec::boss`.
