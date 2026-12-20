# 09: Arquétipo de Cura e Escudo

**What to build:** o Escudo e três cartas que transformam cura em Escudo e Escudo em dano.
- **Escudo**: vida extra temporária de uma tropa. Absorve dano antes da vida, depois das reduções de dano (Guarda real, Muralha de escudos), e some no fim da Batalha. A Fortaleza de ferro devolve dano também do que o Escudo absorveu. A tropa que volta pelo Cemitério ou pela Legião volta sem Escudo.
- **O que conta como cura**: a cura do monge (inclusive a Cura em área), a regeneração do Altar, o pulso da Catedral, a cura dos Mártires, a cura do Relicário e o Poder Cura divina.
- Hoje monge, Altar, Catedral e Cura divina pulam as tropas de vida cheia. Com a Égide ativa, essas curas alcançam também tropas de vida cheia, com os feridos sempre na frente. Sem a Égide, nada muda.
- O bloqueio dos Escudeiros, que hoje devolve o dano bloqueado como cura, deixa de contar como cura: não gera Escudo e não é cortado pela Profana.
- **Égide** (Decreto, Incomum): a cura que sobra numa tropa de vida cheia vira Escudo, até metade da vida máxima.
- **Santuário** (Melhoria em Coluna, Incomum): tropas das construções na área causam mais dano enquanto têm Escudo.
- **Retribuição** (Decreto, Raro): quando um Escudo quebra, causa dano em área igual ao que ele absorveu.
- Na Onda Profana, o Escudo gerado também vale metade.
- As três cartas levam a marca de Cura.
- A barra de vida aparece enquanto a tropa tem Escudo, com o Escudo num trecho claro na ponta.

**Blocked by:** 07 (Arquétipo no sorteio)

**Status:** done

- [x] Escudo na tropa; absorção em função pura testada (reduções primeiro, depois Escudo, depois vida)
- [x] Conversão da cura excedente em Escudo em função pura testada, com o teto; números no `Balance`
- [x] Todas as fontes de cura passam pelo mesmo caminho: monge, Cura em área, Altar, Catedral, Mártires, Relicário e Cura divina
- [x] Com a Égide, as curas alcançam tropas de vida cheia, feridos primeiro; testes no `Sim` com e sem a Égide
- [x] Bloqueio dos Escudeiros fora do caminho de cura; teste: não gera Escudo e não muda na Profana
- [x] Bônus de dano do Santuário pelo caminho dos Decretos de dano (a escala de dano das tropas é reescrita a cada passo)
- [x] Santuário: bônus de dano só enquanto há Escudo
- [x] Retribuição: dano em área igual ao absorvido, dentro do teto de reações por quadro
- [x] Testes no `Sim`: com Égide, curar uma tropa de vida cheia cria Escudo e o golpe seguinte não tira vida; o Escudo não passa de metade da vida máxima; o Escudo some no fim da Batalha
- [x] Testes no `Sim`: cada fonte de cura gera Escudo; na Profana, gera metade; a tropa que volta pelo Cemitério volta sem Escudo
- [x] Testes no `Sim`: com Santuário, a tropa com Escudo causa mais dano que sem; com Retribuição, o Escudo que quebra fere o inimigo ao lado; a Fortaleza de ferro devolve dano absorvido pelo Escudo (ela já devolve o dano bruto, então deve bastar o teste)
- [x] Cartas no catálogo com preço, raridade, texto e marca de Cura
- [x] Barra de vida com o trecho do Escudo; Ficha com os efeitos novos e a origem
- [x] Demo `shield`; `CLAUDE.md` e GDD (catálogo e Unidades) atualizados

## Notas da implementação

- Arquivo novo `src/units/shield.rs`: componente `Shield { amount, absorbed }` (toda unidade nasce com ele zerado, em `equip_new_unit`), funções puras `absorb(shield, damage) -> Absorption { shield, to_health, broken }`, `mended(health, shield, amount, cap)`, `takes_healing(health, shield, cap)`, `shield_cap` e `sanctuary_factor(shield, boost)`, a mensagem `ShieldBroken { troop, absorbed }` e o `ShieldPlugin` (`raise_aegis`, `queue_retributions`).
- Absorção: `apply_strikes` calcula `guarded_damage` (Guarda real, Muralha de escudos), depois `unblocked` (Escudeiros) e só então `shield_blow`, que tira do Escudo e devolve o que sobra para a vida. A explosão da Onda Vingativa (`fire_death_triggers`) passa pelo mesmo `shield_blow`. Dano em área de flechas, Poderes e `bane_hits` só atingem inimigos, que nunca têm Escudo.
- Bloqueio dos Escudeiros: `block_hits` e `blocked` saíram; `DamageBlock` virou redução (`unblocked(damage, block)`) dentro de `apply_strikes`. O dano recebido é o mesmo de antes (0,6 do golpe), sem passar por cura, logo sem Escudo e sem efeito da Profana.
- Caminho único de cura: `TroopHealing` ganhou `shield_cap` (reescrito a cada passo por `raise_aegis` com `aegis_cap`) e os métodos `reaches(health, shield)` e `mend(&mut health, &mut shield, amount)`, que aplica o fator da Profana e converte a sobra em Escudo. Usam `mend`: `heal_allies` (monge), `spread_heals` (Cura em área), `regenerate_troops` (Altar), `pulse_cathedral`, `MartyrHeal` (Mártires e Relicário) e `heal_allies_in_area` (Cura divina). `healed` saiu de `units/troops.rs`. `profane_troop_healing` passou a escrever só o `factor`.
- Feridos primeiro: `guide_monks` procura o ferido mais próximo e, só sem nenhum e com a Égide, o aliado de vida cheia com espaço de Escudo; com o Escudo no teto o monge volta a escoltar. Altar, Catedral e Cura divina curam todos os alcançados de uma vez, então não há ordem a decidir. Monge inimigo nunca gera Escudo (`TroopHealing::of(team)`).
- Números: `decrees.aegis_shield_cap = 0.5` (soma por Égide repetida), `decrees.retribution_damage = 1.0` (multiplica por Retribuição repetida), `decrees.retribution_radius = 1.6 × TILE`, `board.upgrades.sanctuary_damage = 0.25`.
- Santuário: `UpgradeKind::Sanctuary` (Coluna), campo `UpgradeBoost.shield_damage`; o bônus entra em `empower_troops` multiplicando o `DecreeDamage` por `sanctuary_factor`, só enquanto `shield.amount > 0`. Vale para tropas; Torres não têm Escudo.
- Retribuição: o Escudo guarda o total absorvido desde que nasceu; ao zerar, `ShieldBroken` vira `DeathTrigger::Explosion { target: Team::Enemy }` na `DeathTriggerQueue` (teto `max_death_triggers_per_step`), com o efeito visual de `show_death_triggers`, que já passa pelo `fx_budget`. A explosão acontece no passo seguinte ao da quebra quando a quebra vem de outra explosão.
- Cemitério e Legião: `revive_fallen_troops` zera o `Shield`. Fim da Batalha: as tropas são removidas, e o Escudo vai junto.
- Cartas: `CardId::Sanctuary` (Incomum, preço de Melhoria), `CardId::Aegis` (Incomum) e `CardId::Retribution` (Rara), as três com `.marked(Archetype::Healing)`. Ícones: Santuário e Égide usam `Icon_06` (o mesmo escudo da Muralha; o nome no Lote distingue), Retribuição usa um quadro de `Explosion_02`.
- Barra de vida: `bar_change(health, shield, has_bar)` mostra a barra em feridos ou em quem tem Escudo; `bar_fill(health, shield)` dá as frações de vida e de Escudo (a barra inteira vale `max(vida máxima, vida + Escudo)`); `sync_health_bars` reage também a `Changed<Shield>` e a barra tem um terceiro sprite claro logo depois do trecho de vida.
- Ficha: atributos novos `ShieldedDamage` ("Dano com Escudo +25% Santuário", com o Lote de origem), `ShieldCap` ("Escudo da cura que sobra até 50% da vida Égide") e `ShieldBlast` ("Explosão do Escudo que quebra 100% do absorvido Retribuição").
- Demo `shield` em `debug.rs` (`Demo::Shield`, no mesmo `run_battle_demo`): Tabuleiro com dois Monastérios, dois Altares e um Santuário, Égide e Retribuição ativas, captura 10 s depois do começo da Batalha (Formação de até 8 s mais o começo da luta). O Altar já gera Escudo durante a Formação.
- O teste `the_reward_decree_of_an_owned_archetype_comes_more_often` passou a calcular as frações a partir de `Decree::COUNT`, para não quebrar a cada Decreto novo.
- Sem tingimento de sprite para o Escudo: a barra já mostra, e um tint novo disputaria `sprite.color` com o `HitFlash`.
- Depois do ticket 08: o abate feito pela Retribuição é do Esquadrão da tropa cujo Escudo quebrou (`queue_retributions` preenche `DeathTrigger::Explosion.origin` com o Lote do `SquadMember`; tropa avulsa, sem Lote, não dá abate a ninguém). Conta para Sede de sangue, Troféus e Tesouraria como a Morte explosiva. O Golpe de misericórdia só fere inimigos e não passa pelo Escudo.
