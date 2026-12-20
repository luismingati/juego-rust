# 04: IA simples e remoção da IA tática da v4

**What to build:** a Batalha passa a usar uma IA direta para os dois lados, e toda a IA tática da v4 sai do código.
- Cada unidade mira o inimigo mais próximo, anda até ficar no range e bate parada.
- O arqueiro não recua.
- O monge segue e cura o ferido mais próximo; sem ferido, acompanha a Linha de frente aliada mais próxima à distância do seu range; não foge.
- O Corredor corre para o Castelo contornando as tropas.
- O Sitiante e o chefe vão à construção mais próxima.
- As torres mantêm a prioridade (Corredor, Sitiante, mais próximo).
- As unidades se separam sem empurrão, e quem está batendo fica parado.

Ainda não há Formação nem Grito (ticket 05): a luta começa direto.

**Blocked by:** 01 (Grade espacial), 02 (Guarda real e Muralha), 03 (Onda inteira)

**Status:** done

- [x] Um único sistema de alvo para os dois lados, baseado no inimigo mais próximo via grade espacial; troca de alvo só quando o atual morre ou outro está claramente mais perto
- [x] Arqueiros sem recuo; monges com as regras acima; Corredor ao Castelo; Sitiante e chefe à construção mais próxima
- [x] Separação suave sem empurrão por Peso; o Peso sai do código
- [x] Removidos do código: Zona de interceptação, socorro e recuo da Retaguarda, contorno pelas pontas, divisão de frente, linha inimiga e ritmo do bloco, Linha de reunião e a lentidão em contato
- [x] Removidos os testes dessas regras e as demos `wall`, `clash` e `fronts`; `CLAUDE.md` atualizado
- [x] Teste de regressão no `Sim`: lanceiros aliados alcançam e matam arqueiros inimigos que estão atrás de uma frente, sem vai-e-volta
- [x] Testes no `Sim`: arqueiro alcançado não se afasta; monge cura o ferido mais próximo e não foge; Corredor chega ao Castelo; Sitiante e chefe atacam uma construção; uma Batalha comum termina com vitória de um dos lados

## Notas da implementação

- A IA dos dois lados é um único sistema, `think` em `src/units/ai.rs`. O alvo é o inimigo mais próximo no campo inteiro, achado por `SpatialGrid::nearest`, que busca por anéis crescentes de células. O alvo só troca quando morre ou quando outro está mais perto por `retarget_margin` (1,5 tile, regra pura `pick_target`).
- O que ficou da IA inimiga virou `src/units/siege.rs`: Corredor ao Castelo contornando as tropas (`flank_waypoint`), Sitiante e chefe na construção mais próxima (inclusive o Castelo, mantendo a escolhida), brecha pela construção mais fraca. O comum sem tropa alcançável vai à torre que enxerga e depois ao Castelo.
- Decisões:
  - As tropas deixam o Corredor para as torres até ele chegar a `runner_alarm_radius` (8 tiles) do Castelo. Os Caçadores o perseguem em qualquer lugar.
  - Corredores são perseguidos até metade do range (`chase_range`), senão escapam por serem mais rápidos.
  - Quem não alcança o alvo porque um aliado está na frente, a até `queue_depth` (1,5 tile) além do range, espera parado em vez de rodear o bolo. Sem isso o choque girava sem parar.
  - Unidades em regiões do campo sem caminho entre si não se miram (`Regions`, em `core/grid.rs`, recalculada quando a grade muda).
- Separação (`src/units/separation.rs`): sem Peso e sem lentidão em contato. Quem anda cede todo o espaço a quem está parado, parados dividem igual, e o empurrão que mandaria alguém para trás (em relação ao caminho ou ao alvo) vira passo de lado.
- Movimento: se a linha reta até o destino está livre (`Grid::clear_line`), não roda A*.
- Monges (`guide_monks`): curam o ferido mais próximo do campo inteiro e, sem ferido, ficam a um range atrás do guerreiro ou lanceiro aliado mais próximo. Não fogem.
- Removidos: `backline`, `clash`, `enemy_line`, `formation`, `fronts`, `interception`, `outflank`, `Pace`, `Engaged`, `ClashWeightFactor`, `UpgradeBoost.weight`, `Role::clash_weight`, os campos `clash`, `formation`, `backline`, `backline_range_fraction`, `target_keep_factor` e `interact_reach` do `Balance`, as demos `wall` e `clash` e os testes dessas regras.
- `detection_radius` ficou só para a torre que o inimigo comum enxerga quando não há tropa.
