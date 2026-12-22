# 10: Multiplicadores

**What to build:** os atributos de uma construção passam a ser calculados em duas camadas: a soma dos bônus e, depois, os multiplicadores, que multiplicam entre si e não têm teto (ADR 0002). Entrega as duas cartas que multiplicam: Arsenal (Melhoria, Cruz: ×1,5 no dano) e Grande obra (Decreto: os bônus de todas as Melhorias valem ×1,5).

**Blocked by:** None (can start immediately)

**Status:** done

- [x] O cálculo de atributos tem uma camada de soma e uma de multiplicação, aplicada depois; sem multiplicador, nenhum número do jogo muda
- [x] Arsenal multiplica o dano das construções na Cruz; dois Arsenais sobre o mesmo Lote multiplicam entre si
- [x] Grande obra multiplica a parte da soma que vem de Melhorias, nos atributos percentuais; não mexe em contagens inteiras nem em outros multiplicadores; cópias do Decreto multiplicam entre si
- [x] Nenhuma das duas tem teto de valor
- [x] As duas cartas são Raras, com preço de primeira estimativa no balanceamento, e entram no sorteio da Mão; a Grande obra entra também nas escolhas de Decreto
- [x] A Ficha mostra os multiplicadores separados dos bônus somados, com a origem de cada um, e destaca os Lotes de origem
- [x] A Ficha do Arsenal mostra formato, efeito e quantas construções afeta, como as outras Melhorias
- [x] Cenários no `Sim`: dois Arsenais sobre um Quartel; Arsenal com Forja (soma antes, multiplica depois); Grande obra com Forja
- [x] Testes puros da conta de soma e multiplicação
- [x] Demo de captura da Ficha em duas camadas; lista de demos do `CLAUDE.md` atualizada
- [x] GDD atualizado: a ordem da conta e as duas cartas no catálogo

## Notas da implementação

- A camada de multiplicadores fica em `board/influence.rs`: `UpgradeBoost` ganhou o campo `multipliers: Multipliers` (hoje só `damage`, que nasce em 1). `UpgradeBoost::plus` soma os bônus e multiplica os multiplicadores (`Multipliers::times`); `boosted` e `boosted_tower` aplicam `base × (1 + soma) × multiplicador`. Um atributo novo que multiplique entra como campo de `Multipliers`, no `times` e no `boosted`.
- Arsenal é `UpgradeKind::Arsenal` (Cruz), e o efeito está em `UpgradeBoost::with` (`multipliers.damage *= arsenal_damage`); o número é `UpgradeBalance::arsenal_damage` (1,5). Vale para tropas e Torre (`benefits_from`).
- Grande obra é `Decree::GreatWork`. `great_work_factor(decrees, &DecreeBalance)` (`cards/decrees.rs`) devolve `1,5^cópias`; `UpgradeBoost::amplified(fator)` multiplica só os campos em porcentagem (`damage`, `speed`, `health`, `cadence`, `range`, `shield_damage`); `amplified_construction_boost(board, lot, &BoardBalance, fator)` (`board/refinements.rs`) amplia só a parte que vem de `upgrade_boost`, antes de somar Aprimoramento e Alojamento. `construction_boost` continua existindo e é o mesmo com fator 1.
- Quem aplica a Grande obra: `mustered_squad` (`board/squads.rs`) para os Esquadrões, `boost_board_buildings` (`board/influence.rs`) para a Torre e `fill_totals` para a Ficha. `squad_for` continua sem Decretos, como já era com o Recrutamento. `boost_board_buildings` agora refaz o boost de todas as construções quando `Decrees` muda, para a Torre sentir um Decreto jogado depois dela.
- Ficha (`board/sheet.rs`): `SheetAttribute::DamageMultiplier` e `UpgradeMultiplier` são os últimos casos do enum, então saem no fim da lista; `SheetAttribute::layer()` e `LotSheet::layers()` dizem a camada de cada linha (`SheetLayer::{Title, Sum, Multiplier}`), e a view pinta a camada de multiplicadores com outra tinta (`layer_ink`, `board/sheet_view.rs`). `times(fator)` escreve "×2,25". A linha da Grande obra só aparece se a construção recebe alguma Melhoria em porcentagem (`UpgradeKind::is_percentage`).
- Preços: `CardPrices::arsenal` e `CardPrices::great_work`, 60 cada (primeira estimativa, acima das Raras de 50 e abaixo da Lendária de 80). Nenhuma das duas tem Arquétipo. A Grande obra entra na escolha de Decreto e no Selo Real por estar em `Decree::ALL`.
- Arte: Arsenal usa `Icon_09` (o X vermelho) e a Grande obra, `Icon_01` (o martelo).
- **Para o ticket 11 (Espelho)**: o único ponto que liga Melhoria a Lotes afetados é `placed_upgrades_affecting` (`board/influence.rs`); `upgrade_boost` faz o `fold` de `with_placed` sobre o que ele devolve. Se o Espelho entrar ali como a Melhoria efetiva (a `PlacedUpgrade` copiada, com a área calculada a partir do Lote do Espelho), o Arsenal copiado multiplica sozinho, porque o multiplicador nasce dentro de `with`, e a Grande obra amplia a cópia de graça, porque atua sobre o resultado de `upgrade_boost`. A Ficha lê as origens de `upgrade_sources`, derivada da mesma função: o Espelho só precisa decidir o nome da origem. `UpgradeKind::is_percentage` tem de responder pela Melhoria copiada, não pelo Espelho.
- Desvio: a Grande obra não amplia a regeneração do Altar. O ticket fala em atributos percentuais e a regeneração é um valor fixo por segundo; o texto da carta diz "bônus em %" para não prometer o Altar.
- Desvio: a Casa da Moeda (dano negativo) e o Aprimoramento de dano entram na soma, então o Arsenal multiplica o total já descontado.
- Demo: `JUEGO_DEMO=multipliers`.
