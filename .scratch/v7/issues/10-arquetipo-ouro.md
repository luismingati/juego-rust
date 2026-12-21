# 10: Arquétipo de Ouro

**What to build:** três cartas que transformam ouro guardado em força na Batalha.
- O ouro guardado é medido uma vez, no começo da Batalha, e nada é gasto.
- **Mercenários** (Decreto, Incomum): +1% de dano das tropas a cada 10 de ouro guardado, com teto.
- **Cofre-forte** (Melhoria em Cruz, Incomum): para as construções na área, o ouro guardado conta em dobro em Mercenários e Soldo.
- **Soldo** (Decreto, Raro): +1 tropa por Esquadrão a cada 50 de ouro guardado, com teto e dentro do teto de tropas vivas.
- As três cartas levam a marca de Ouro.
- A Ficha da construção mostra o bônus de dano e de tropas que ela recebe do ouro guardado agora, com a origem.

**Blocked by:** 03 (Juros com teto crescente), 07 (Arquétipo no sorteio)

**Status:** done

- [x] Bônus de dano e de tropas por ouro guardado em funções puras testadas, com teto e com o dobro do Cofre-forte; números no `Balance`
- [x] Medição do ouro guardado no começo da Batalha
- [x] Bônus de dano dos Mercenários pelo caminho dos Decretos de dano (a escala de dano das tropas é reescrita a cada passo)
- [x] Soldo somado ao Esquadrão junto de Recrutamento, Alojamento e Aprimoramentos, respeitando o teto de tropas vivas
- [x] Testes no `Sim`: com Mercenários, as tropas causam mais dano com ouro guardado do que sem; o bônus para no teto; ouro ganho durante a Batalha não muda o bônus
- [x] Testes no `Sim`: com Soldo, o Esquadrão sai maior com ouro guardado; com Cofre-forte, só as construções na Cruz recebem o dobro
- [x] Teste no `Sim`: com o Tesouro do Rei, os Juros sem teto fazem o bônus crescer de uma rodada para a outra
- [x] Cartas no catálogo com preço, raridade, texto e marca de Ouro
- [x] Ficha recebe o ouro guardado (hoje só recebe Tabuleiro, Decretos e `Balance`) e mostra os efeitos novos com a origem, atualizada quando o ouro muda no Planejamento
- [x] Total de tropas da Ficha igual ao Esquadrão que sai de fato (hoje não soma Casa nem Relíquia); teste
- [x] GDD (catálogo) atualizado

## Notas da implementação

- Arquivo novo `src/economy/hoard.rs` (`HoardPlugin`, agregado em `EconomyPlugin`): recurso `Hoard { gold }` (o ouro medido), `HoardBalance` e as funções puras `counted_gold(gold, vaults)`, `mercenary_bonus`/`mercenary_factor`, `pay_troops`, `paid(squad, gold, ..)` e `hoard_in_effect(phase, treasury, measured)`.
- Medição: `measure_hoard` roda em `OnEnter(RunPhase::Battle)` antes de `field_squads` e copia `Treasury.gold` para `Hoard`. Nada é gasto, e o `Hoard` só muda na próxima Batalha (não é zerado ao sair nem no reinício, porque é sempre medido de novo antes de ser lido).
- Números no `Balance` (`balance.hoard`): `mercenary_gold_step = 10`, `mercenary_damage_per_step = 0.01`, `mercenary_max_bonus = 0.5`, `pay_gold_step = 50`, `pay_max_troops = 3`. Cópias repetidas do Decreto multiplicam o bônus e o teto, como no Pacto de sangue.
- Mercenários (`Decree::Mercenaries`): `empower_troops` (`units/decree_effects.rs`) multiplica o `DecreeDamage` por `mercenary_factor`, lendo o `Hoard` e o `UpgradeBoost.vaults` da tropa. Torres não passam por ali e não recebem nada.
- Soldo (`Decree::Pay`): `paid` entra em `mustered_squad` (`board/squads.rs`), função pura nova com a conta inteira do Esquadrão (`squad_for` → Recrutamento → Soldo → Linhagem → Relíquia). `fielded_squads` aplica o teto de tropas vivas na ordem do Tabuleiro, e `field_squads` só põe em campo o que ela devolve.
- Cofre-forte (`UpgradeKind::Vault`, Cruz, carta `CardId::Vault`, preço de Melhoria comum): campo novo `UpgradeBoost.vaults`, contador como `revives` e `bounty`. Cada Cofre que alcança a construção soma uma vez o ouro (um dobra, dois triplicam); o teto de Mercenários e Soldo não muda. O ícone é uma pedra de ouro do Tiny Swords.
- As três cartas têm `.marked(Archetype::Gold)` e entraram na lista do teste de `cards/archetypes.rs`.
- Ficha: `lot_sheet` e `building_sheet` recebem também `&RunLoadout` e o ouro (`gold: u32`). `SheetSource` passa `hoard_in_effect`: o `Treasury` no Planejamento (a Ficha é refeita todo quadro, então acompanha o ouro) e o `Hoard` na Batalha (ouro ganho na luta não mexe na Ficha).
  - Atributos novos: `SheetAttribute::HoardDamage` ("Dano do ouro guardado +12% Mercenários", logo depois de Dano, separado porque multiplica em vez de somar com a Forja) e `HoardWeight` ("Ouro guardado ×2 Cofre-forte", com o Lote do Cofre contornado).
  - Soldo entra como origem de Tropas só quando está rendendo ao menos uma tropa; Mercenários aparece sempre que está ativo, mesmo com +0%.
- Total de Tropas da Ficha: passou a ser o tamanho devolvido por `fielded_squads` menos o tamanho base do nível, então inclui Alojamento, Aprimoramento, Recrutamento, Soldo e a Relíquia Trombeta de Guerra (que ganhou origem na linha) e respeita o teto de tropas vivas. A Linhagem não muda o tamanho do Esquadrão, só o `UpgradeBoost`, e os bônus dela continuam fora da Ficha (não era pedido).
- Testes: puros e no `Sim` em `economy/hoard.rs` (medição, dano com e sem ouro lendo o `Swing`, teto, ouro ganho na Batalha, Soldo, teto de tropas vivas, Cofre-forte só na Cruz, Tesouro do Rei entre duas rodadas); Ficha em `board/sheet.rs` (linhas com origem, fora do Cofre, Torre, Relíquia e teto, e o teste no `Sim` que compara o total com as tropas que saem).
- Dois testes deixaram de fixar a contagem de Decretos: o de `rounds/enemy_choice.rs` usa `Decree::COUNT` na fração esperada; o de `cards/mod.rs` passou a 10 Melhorias e 10 Decretos.
- `.scratch/v7/baseline.txt` não foi regenerado. O bot não mudou: joga as cartas novas pelas regras gerais.
