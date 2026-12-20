# 04: Traços de Onda

**What to build:** uma Onda pode ter Traços, regras extras que valem para todos os seus inimigos, independentes da Facção e do Papel.
- **Blindada**: recebe metade do dano de arqueiros e de Torres, inclusive o dano em área das flechas e das Torres. Poderes não são reduzidos.
- **Vingativa**: o inimigo explode ao morrer e fere as tropas num raio pequeno.
- **Regenerante**: o inimigo recupera uma fração da vida máxima por segundo.
- **Veloz**: +25% de velocidade e de cadência.
- **Profana**: a cura recebida pelas tropas vale metade.
- **Miserável**: abates não pagam ouro, inclusive o ouro extra de Tesouraria, Flechas de caça, Espólio de guerra e Aprimoramento do Mercado.
- As elites das rodadas 5 e 10 vêm com 1 Traço sorteado, mostrado no Espólio da rodada anterior. As outras rodadas ficam sem Traço até o ticket 05. O chefe nunca tem Traço.
- A prévia da Onda mostra o ícone, o nome e a regra de cada Traço, e os inimigos de uma Onda com Traço têm um tingimento próprio.

**Blocked by:** v6 completa (Onda inteira, IA simples, Formação e Grito)

**Status:** done

- [x] Traço como valor do plano da Onda (0 a 2, diferentes entre si), com nome, texto de uma linha, ícone e cor
- [x] Números de cada Traço no `Balance`
- [x] Blindada pela redução de dano por tipo de atacante da v6, que hoje só reconhece o arqueiro: estendida às Torres e ao dano em área de Flechas de fogo, Flechas perfurantes e Torre incendiária
- [x] Vingativa dentro do teto de reações em cadeia por quadro
- [x] Regenerante, Veloz e Profana
- [x] Miserável numa regra única consultada por todos os sistemas que pagam ouro por abate
- [x] Testes no `Sim`, um por Traço: o Blindado perde metade da vida para flechas e o mesmo para corpo a corpo; o Vingativo fere a tropa ao lado ao morrer; o Regenerante recupera vida; o Veloz chega antes de um comum; na Profana a mesma cura recupera metade; na Miserável o abate não paga ouro
- [x] Teste no `Sim`: as elites têm 1 Traço e o chefe não tem
- [x] Prévia da Onda com os Traços; tingimento dos inimigos, que continua depois da troca de animação e do clarão de golpe
- [x] GDD (Ondas) atualizado, sem o "teto de inimigos vivos" que a v6 removeu

## Notas da implementação

- Arquivo novo `src/rounds/traits.rs`: `WaveTrait` (`Armored`, `Vengeful`, `Regenerating`, `Swift`, `Profane`, `Miserly`, com `name()`, `rule(&TraitBalance)`, `icon_path()`, `tint()`), `WaveTraits` (valor `Copy` com até `MAX_WAVE_TRAITS = 2` Traços diferentes; também é o componente de cada inimigo da Onda), `TraitBalance`, `draw_traits(count, taken, rng)` e `fixed_wave_traits(round, waves, balance, rng)`. Plugins `TraitsPlugin` (lógica) e `TraitsViewPlugin` (tingimento), este agregado no novo `RoundsViewPlugin`.
- Plano da Onda: `WavePlan.traits` e `WavePreview.traits`; `WavePlan::with_traits`. `plan_wave_for` sempre devolve o plano sem Traço; quem põe os Traços é a opção: `FactionOption.traits`, aplicado em `FactionOption::plan`. `fixed_option` sorteia o Traço da elite com um `GameRng` semeado pela `seed` da própria opção, então o sorteio não consome a sequência global e a prévia, o Espólio e a Onda batem.
- `spawn_wave_enemies` ganhou o parâmetro `traits: WaveTraits` (depois de `faction`) e insere o componente em cada inimigo. `equip_trait_bearers` (antes de `GameSet::Ai`, em `Changed<WaveTraits>`) dá `ArrowGuard` ao Blindado e `UpgradeBoost { speed, cadence }` ao Veloz, então inserir `WaveTraits` num inimigo avulso já liga o Traço.
- Números em `Balance.traits`: `armored_reduction = 0.5`, `vengeful_damage = 18.0`, `vengeful_radius = 1.2 × TILE`, `regenerating_per_sec = 0.03`, `swift_bonus = 0.25`, `profane_healing = 0.5`, `elite_traits = 1`.
- Blindada: `guarded_damage` passou a receber `DamageSource { Unit(kind), Tower, Unknown }` no lugar de `Option<UnitKind>`; `ArrowGuard` vale para `shoots_arrows()` (arqueiro ou Torre). O `SystemParam` `Attackers` (`units/damage_guard.rs`) resolve a origem pela entidade do atacante (`UnitKind` ou `TowerGun`). O dano em área (`wound`, usado por `burn_around_hits` e `pierce_behind_hits`) agora passa por `guarded_damage` com a origem do atirador, o que também faz a Guarda real e a Muralha de escudos valerem contra dano em área. Poderes e explosões continuam sem redução. Se o arqueiro morrer com a flecha no ar, a flecha segue sem contar como de arqueiro.
- Vingativa: `DeathTrigger::Explosion` ganhou `target: Team`; `queue_vengeful_blasts` (em `Cleanup`, antes de `despawn_dead`) põe a explosão com `target: Team::Player` na mesma `DeathTriggerQueue` da Morte explosiva, logo dentro de `max_death_triggers_per_step`. O dano é fixo (não cresce com a rodada) e não passa por guardas. `show_death_triggers` agora passa pelo `fx_budget` (`admit_impacts`, prioridade = dano ou cura do gatilho, `ImpactFx`), o que vale também para a Morte explosiva e os Mártires.
- Regenerante: `regenerate_bearers` em `GameSet::Combat` (roda também na Formação, sem efeito com vida cheia).
- Profana: recurso `TroopHealing { factor }` (`units/troops.rs`), recalculado a cada passo por `profane_troop_healing` (0,5 enquanto houver inimigo Profano vivo). Todas as curas de tropa passam por `TroopHealing::received`: monge, Cura em área, Altar, Catedral, Mártires/Relicário e Cura divina. O bloqueio dos Escudeiros não passa.
- Miserável: regra única `kill_payout(amount, traits)` em `economy/bounty.rs`, consultada por `pay_kill_gold` (base, Espólio de guerra e Aprimoramento do Mercado), `pay_treasury_bounty` e `pay_kill_bonus`. Com zero, nenhum deles escreve `KillGoldEarned`.
- Veloz: o teste compara distância percorrida e dano causado em tempo fixo com unidades avulsas, não "chegar antes" numa Batalha de run.
- Elites: as rodadas 5 e 10 têm 1 Traço (`elite_traits`); chefe, respiro e as rodadas com escolha ficam sem Traço até o ticket 05, que só precisa preencher `FactionOption.traits` em `faction_options` (use `draw_traits` com os já tomados).
- Tela: `spawn_trait_rows` e `trait_label` em `ui/wave_preview.rs` mostram ícone, "Onda <nome>" e a regra na prévia da Onda e na carta do Espólio (inclusive a da rodada de inimigo fixo). Os ícones são os do pacote (`Icon_03` a `Icon_09`).
- Tingimento: `tint_trait_bearers` roda todo quadro depois de `sync_facing`, reaplica `WaveTraits::tint()` quando a cor do sprite difere e pula quem está com `HitFlash` (agora `pub`); com 2 Traços as cores se misturam. Conferido por captura com um Traço forçado (inimigos vermelhos Blindados ficam arroxeados).
- Sem demo nova: a demo `traits` é do ticket 05.

