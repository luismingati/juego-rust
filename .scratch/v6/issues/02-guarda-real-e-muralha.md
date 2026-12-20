# 02: Guarda real e Muralha de escudos viram redução de dano

**What to build:** a Guarda real (Especialização do Quartel) e a Muralha de escudos (Aprimoramento do Quartel) deixam de usar o Peso. Com a Guarda real, os guerreiros recebem 35% menos dano de qualquer fonte. Com a Muralha de escudos, recebem 50% menos dano de arqueiros. Os textos das cartas e das Fichas descrevem o novo efeito. Isso tira essas duas escolhas do Peso antes de ele ser apagado no ticket 04.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Redução de dano por tipo de atacante, aplicada ao receber o golpe, em função pura testada (as duas reduções se multiplicam quando ambas valem)
- [x] Guarda real: 35% menos dano recebido pelos guerreiros do Quartel que a escolheu; números no `Balance`
- [x] Muralha de escudos: 50% menos dano de arqueiros para os guerreiros do Quartel que a escolheu; números no `Balance`
- [x] Textos da Especialização e do Aprimoramento atualizados, sem citar Peso
- [x] Testes no `Sim`: um guerreiro com Guarda real perde 35% menos vida que um comum sob o mesmo ataque; com Muralha de escudos, perde metade sob flechas e o mesmo que um comum sob golpes corpo a corpo
- [x] Guarda real e Muralha de escudos não alteram mais o Peso

## Notas da implementação

- `src/units/damage_guard.rs` traz os componentes `DamageGuard` (redução contra tudo) e `ArrowGuard` (redução contra arqueiros) e a função pura `guarded_damage`, que multiplica as duas reduções e limita cada uma a 0..1.
- `apply_strikes` aplica a redução ao receber o golpe, olhando o `UnitKind` do atacante. Se o arqueiro morrer com a flecha no ar, a flecha não conta como de arqueiro.
- Os Escudeiros (`block_hits`) bloqueiam sobre o dano já reduzido, para que a Muralha de escudos com Escudeiros não devolva mais vida do que o golpe tirou.
- Números no `Balance`: `specializations.royal_guard_reduction = 0.35` e `refinements.shield_wall_arrow_reduction = 0.5`. `Refinement::Weight` virou `Refinement::ShieldWall` e não gera mais `UpgradeBoost.weight`; a Guarda real não insere mais `ClashWeightFactor`. O Peso em si continua em `units/clash.rs` até o ticket 04.
- Na Ficha, a Muralha aparece como "Dano de flechas -50% Muralha de escudos" (o atributo `Peso` saiu da Ficha).
