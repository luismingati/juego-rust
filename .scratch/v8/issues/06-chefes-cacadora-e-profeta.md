# 06: Chefes: Caçadora e Profeta

**What to build:** completa os quatro Chefes. A Caçadora (arqueiro) mira a Retaguarda com flechas que explodem. O Profeta (monge) cura os seus e chama reforços até cair.

**Blocked by:** 05 (Chefes: Conquistador e Guardião), 11 (Exaustão)

**Status:** done

- [x] A Caçadora prioriza arqueiros e monges do jogador, ataca os outros quando não há Retaguarda e não vai atrás do castelo enquanto houver tropas
- [x] A flecha da Caçadora causa dano em área pequena
- [x] O Profeta cura como um monge e chama 6 inimigos comuns da rodada a cada 12 s, até 5 vezes por Batalha
- [x] Os reforços entram pela entrada, não pagam ouro e respeitam o teto de inimigos vivos, se ele já existir
- [x] Os reforços param na Exaustão, e a luta contra o Profeta sempre termina
- [x] Uma Batalha não é vencida enquanto o Profeta estiver vivo
- [x] Os quatro Chefes entram no sorteio; demos de captura; GDD atualizado

## Notas da implementação

- Reforços em `src/rounds/reinforcements.rs`: `Summoner` (relógio e chamadas que restam, no Profeta) e a marca `Reinforcement`. `KillGold::pay` não paga nada por quem tem a marca, o que cobre abate, Tesouraria, Flechas de caça, Mercado e Troféus. Números em `BossBalance::prophet_call`.
- "Inimigos comuns" são os da mistura da Facção na rodada, sem elite e com Papel comum. Levam os Traços e o `Empowered` da Onda. Contam como abate e no Vazamento.
- Uma chamada cortada pelo teto é gasta mesmo assim. Numa revanche, as 5 chamadas recomeçam.
- Caçadora: a marca `RearguardHunter` (`src/units/ai.rs`) usa o mesmo caminho de preferência das Flechas de caça, e a explosão reusa `SplashShots`.
- Formação: Chefe arqueiro ou monge fica na coluna do seu tipo, atrás da escolta. Na frente, os dois morreriam sem mostrar a regra.
- Vida e dano (Caçadora 35× e 4×, Profeta 28×) são um ponto de partida; o ticket 14 ajusta.
- Prévia da Onda (pendência do 05): a revanche com todos os tipos cobria a Mão. Agora comuns e elites do mesmo tipo dividem a linha ("41 Guerreiros + 14 de elite"), o painel ficou mais largo e os ícones diminuem quando há Chefe. Conferido nas demos `crowded-rematch` e `crowded-notice` com "Reforçados" e 5 Traços.
- As prévias altas ainda cobrem o painel de Poderes no Planejamento, como já acontecia antes.
- Demos novas: `huntress`, `prophet`, `crowded-rematch`, `crowded-notice`.
