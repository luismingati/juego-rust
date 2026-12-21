# 08: Arquétipo de Abate

**What to build:** três cartas que fazem cada abate alimentar o próximo.
- **De quem é o abate**: do Esquadrão da tropa que deu o golpe; da Torre que atirou; de ninguém, se veio de um Poder; do Esquadrão da tropa que explodiu, na Morte explosiva.
- **Sede de sangue** (Decreto, Incomum): cada abate dá +4% de cadência ao Esquadrão que matou, até o fim da Batalha, com teto. Vale também para Torres.
- **Troféus** (Melhoria em Linha, Incomum): abates das construções na área contam em dobro para os efeitos de abate e para o ouro.
- **Golpe de misericórdia** (Decreto, Raro): o dano que sobra de um abate passa para o inimigo mais próximo do morto, e pode encadear.
- As três cartas levam a marca de Abate.
- A Ficha da construção mostra a cadência acumulada da Sede de sangue durante a Batalha e o efeito dos Troféus, com a origem.

**Blocked by:** 07 (Arquétipo no sorteio)

**Status:** done

- [x] Autoria do abate em função pura testada, incluindo Torre, Poder e explosão da Morte explosiva
- [x] Poderes e Morte explosiva passam a registrar autoria (hoje o abate fica com quem bateu por último); a explosão leva a construção de origem da tropa que explodiu
- [x] O relatório da Batalha usa a mesma autoria
- [x] Ouro por abate numa regra única, consultada pelos sistemas que hoje pagam separados (base, Tesouraria, bônus de abate e Aprimoramento do Mercado)
- [x] Sede de sangue: acúmulo por Esquadrão, zerado no fim da Batalha; bônus e teto no `Balance`
- [x] Troféus: abate em dobro para Sede de sangue e para o ouro (base, Tesouraria, Flechas de caça e Espólio de guerra)
- [x] Golpe de misericórdia: dano excedente em função pura testada; encadeamento dentro do teto de reações por quadro
- [x] Testes no `Sim`: com Sede de sangue, o Esquadrão ataca mais rápido depois de abater e volta ao normal na Batalha seguinte; com Troféus, o mesmo abate rende o dobro de ouro e de acúmulo; com Golpe de misericórdia, um golpe grande mata dois inimigos fracos
- [x] Teste no `Sim`: a explosão da Morte explosiva dá o abate ao Esquadrão da tropa que explodiu
- [x] Teste no `Sim`: numa Onda Miserável, os Troféus não geram ouro
- [x] Cartas no catálogo com preço, raridade, texto e marca de Abate
- [x] Ficha recebe o acumulado da Batalha e mostra os efeitos novos com a origem
- [x] GDD (catálogo) atualizado

## Notas da implementação

- Módulo novo `src/units/kills.rs` (`KillsPlugin`, agregado em `UnitsPlugin`): autoria do abate, Sede de sangue e a fila do Golpe de misericórdia. Números em `Balance.kills` (`KillBalance`): `bloodthirst_cadence_per_kill = 0.04`, `bloodthirst_max_cadence = 0.6`, `mercy_blow_share = 1.0`, `mercy_blow_reach = 3 × TILE`. O número dos Troféus fica com as outras Melhorias: `board.upgrades.trophies_extra_kills = 1`.
- Autoria: `KillCredit { Squad(Lot), Tower(Lot), Nobody }` e as funções puras `kill_credit(Blow)` (`Blow { Troop(Option<Lot>), Tower(Lot), Power, Explosion(Option<Lot>) }`) e `resolved_credit(claim, striker)`. `LastAttacker` continua como estava (não mexi em `apply_strikes`). Poder, explosão e Golpe de misericórdia põem no inimigo o componente `KillClaim(KillCredit)` só quando o golpe mata (`slain(before, after)`), e a reivindicação vence o `LastAttacker`. Um Poder que só fere não tira o abate de quem matar depois.
- Ponto único: `credit_kills` (`GameSet::Cleanup`, antes de `despawn_dead`) escreve uma mensagem `EnemyKilled { enemy, position, credit, attacker, count, excess }` por inimigo morto. Todos os consumidores rodam `.after(credit_kills)` e leem a mensagem: `pay_kill_gold`, `pay_treasury_bounty`, `pay_kill_bonus`, `feed_bloodthirst`, `queue_mercy_blows` e `record_kills` (relatório). Efeito novo de abate deve ler `EnemyKilled`, não varrer os mortos.
- Tropa que deu o golpe e já morreu: a autoria cai no mapa `BattleReport::source`, então o abate de uma flecha em voo ainda vai para o Esquadrão (antes a Tesouraria não pagava nesse caso).
- Explosão: `UnitDied` ganhou `lot: Option<Lot>` e `DeathTrigger::Explosion` ganhou `origin: Option<Lot>`; `death_triggers` recebe a origem. A explosão da Vingativa usa `origin: None`.
- Ouro: `kill_payout(amount, kills, traits)` é a regra única (Miserável zera, Troféus multiplica). Base com Espólio de guerra, Tesouraria, Flechas de caça e o Aprimoramento do Mercado usam `kill.count`: os Troféus dobram todo o ouro por abate, como diz a spec. O pagamento sai de um só lugar, `KillGold::pay` em `src/economy/bounty.rs`.
- Troféus: campo `UpgradeBoost.trophies` e `kill_count(trophies, &UpgradeBalance)`; dois Troféus na mesma Linha fazem o abate contar 3 vezes. Vale para Esquadrões e Torres da Linha. A Tesouraria continua pagando só abates de Esquadrão.
- Sede de sangue: recurso `Bloodthirst` (abates por Lote, já contados com Troféus), zerado em `OnEnter` e `OnExit` da Batalha; `bloodthirst_cadence(kills, decrees, balance)` com teto por acúmulo do Decreto. A cadência não mexe em `resolve_attacks` nem em `fire_towers`: `hasten_the_bloodthirsty` (em `CombatStep::Resolve`) gasta o `AttackCooldown` mais rápido (`hastened`), o que equivale a dividir o intervalo por `1 + cadência` e se multiplica com Oficina e Aprimoramento. Como roda em `Resolve`, não age antes do Grito.
- Golpe de misericórdia: `excess_damage(health)` e `mercy_damage(excess, decrees, balance)`; variante `DeathTrigger::MercyBlow { at, damage, reach, credit }` na mesma `DeathTriggerQueue` (logo dentro de `max_death_triggers_per_step`), resolvida em `fire_death_triggers` com `mercy_victim` (o inimigo vivo mais próximo do morto). Um elo da cadeia por passo. O abate encadeado fica com o crédito do primeiro abate, vale para qualquer morte de inimigo (inclusive por Poder, que continua sem dono) e o dano não passa por guardas, como as explosões. O efeito visual reaproveita a explosão pequena e passa pelo `fx_budget`.
- Diferente do ticket: o Golpe de misericórdia tem alcance (`mercy_blow_reach`, 3 tiles); sem inimigo nesse raio o dano se perde. A spec só diz "o mais próximo do morto".
- Relatório: `record_strikes` soma só o dano; os abates vêm de `record_kills`, pela mesma autoria. Abate de Poder não entra em nenhuma construção.
- Ficha: `battle_lot_sheet(.., kills)` e `battle_building_sheet(.., kills)`; `lot_sheet` e `building_sheet` chamam com 0. `SheetSource` passa `Bloodthirst::kills(lot)`. Atributos novos: `KillCount` ("Abates ×2 Troféus", com o Lote de origem), `CadencePerKill` ("Cadência por abate +4% Sede de sangue") e `KillCadence` ("Cadência acumulada +20% Sede de sangue", só com abates na Batalha). A Sede de sangue aparece em Esquadrões que lutam e na Torre, não no Monastério.
- Cartas: `CardId::Trophies` (Melhoria, Incomum, 35), `CardId::Bloodthirst` (Decreto, Incomum, 50) e `CardId::MercyBlow` (Decreto, Raro, 50), todas com `.marked(Archetype::Kill)`.
- Sem demo nova e sem captura de tela: as artes das cartas são conferidas pelos testes de arte existentes.

