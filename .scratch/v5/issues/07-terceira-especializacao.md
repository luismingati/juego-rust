# 07: 3ª Especialização

**What to build:** a escolha do nível 3 passa a oferecer 3 Especializações. A nova opção de cada construção é uma ponte com outra mecânica:
- **Quartel, Guarda real:** guerreiros com Peso muito maior no Choque de linhas.
- **Lançaria, Caçadores:** os lanceiros perseguem Corredores (exceção à regra de que tropas não perseguem Corredores) e causam dano dobrado neles.
- **Arquearia, Flechas de caça:** abates dos arqueiros desse Esquadrão dão ouro extra.
- **Monastério, Relicário:** a morte de um monge dispara o efeito do Mártires duas vezes e, sem o Decreto, uma cura pequena em volta.
- **Torre, Torre de vigia:** dano dobrado em Sitiantes.

Mercado e Alojamento continuam sem Especialização.

**Blocked by:** 02 (Tela de escolha genérica)

**Status:** done

- [x] As 5 opções novas com nome e texto; a tela mostra 3 opções; números no `Balance`
- [x] Testes que fixavam "2 opções" atualizados para 3
- [x] Teste no `Sim`: a Guarda real vence um choque que antes era empate de Peso
- [x] Teste no `Sim`: lanceiros Caçadores alcançam e matam um Corredor
- [x] Teste no `Sim`: Flechas de caça rendem mais ouro por abate do que a Arquearia sem ela
- [x] Teste no `Sim`: a morte de um monge Relicário cura aliados em volta, com e sem o Mártires (com o Decreto, em dobro)
- [x] Teste no `Sim`: a Torre de vigia mata um Sitiante mais rápido que a Torre comum
- [x] A Ficha mostra a Especialização nova

**Notas da implementação:**
- `specialization_options` devolve `[Specialization; 3]`; a 3ª opção de cada construção é `RoyalGuard`, `Hunters`, `HuntingArrows`, `Reliquary` e `Watchtower`. Números em `SpecializationBalance` (`royal_guard_weight` ×3, `hunter_runner_damage` ×2, `hunting_arrows_gold` +2, `reliquary_heal` 20 em 2 tiles, `watchtower_besieger_damage` ×2).
- Guarda real: componente `ClashWeightFactor` (em `units/clash.rs`) multiplica o Peso do corpo no `resolve_bodies`.
- Caçadores: `RunnerHunter` + `hunted_runner` (em `units/runner.rs`) fazem o lanceiro perseguir o Corredor mais próximo no alcance de detecção, antes de qualquer outra regra; o dano dobrado vem de `RoleBane`, que também dá o dano dobrado da Torre de vigia em Sitiantes (dano extra aplicado depois de `CombatStep::Apply`).
- Flechas de caça: `KillBonus` no arqueiro; `pay_kill_bonus` paga o extra pelo `LastAttacker`, como o Tesouro faz, e mostra o número de ouro um pouco mais alto. Não é dobrado pelos Espólios de guerra.
- Relicário: `queue_reliquary_heals` põe na fila de gatilhos de morte mais um `MartyrHeal` (o do Mártires, se houver o Decreto; senão a cura pequena). Somado ao gatilho normal, o Mártires sai em dobro.
- A Ficha já mostrava o nome da Especialização no título; ganhou teste com as novas. Etiquetas do Tabuleiro: Guarda, Caçadores, Caça, Relíquia, Vigia.
