# 07: Arquétipo no sorteio

**What to build:** cada carta pode ter a marca de um Arquétipo (Morte, Abate, Cura ou Ouro), e cartas de um Arquétipo que o jogador já tem pesam o dobro no sorteio.
- Marcas das cartas atuais:
  - **Morte**: Pacto de sangue, Morte explosiva, Mártires, Cemitério;
  - **Abate**: Espólio de guerra, Tesouraria;
  - **Cura**: Monastério, Altar, Cura divina;
  - **Ouro**: Mercado, Usura.
- O jogador "tem" um Arquétipo quando tem uma carta dele: construção ou Melhoria no Tabuleiro, Decreto ativo ou Poder num espaço.
- O peso vale na Mão, na escolha pós-elite e no Decreto de prêmio do Espólio, e se multiplica com o peso atual de construção que pode subir de nível.
- A marca não aparece para o jogador.

**Blocked by:** 05 (Espólio com 3 opções), 06 (Escolha pós-elite)

**Status:** done

- [x] Marca opcional de Arquétipo no catálogo, no máximo uma por carta
- [x] Arquétipos que o jogador tem, em função pura testada (Tabuleiro, Decretos e Poderes); o sorteio da Mão passa a receber os Decretos ativos, que hoje não recebe
- [x] Peso de Arquétipo no sorteio em função pura; número no `Balance`
- [x] Teste por amostragem: com um Cemitério no Tabuleiro, as cartas de Morte aparecem mais do que sem ele; cartas sem marca não mudam
- [x] Teste por amostragem: o mesmo peso vale na escolha pós-elite e no Decreto de prêmio
- [x] Os testes atuais de participação por raridade e do contador de azar continuam passando
- [x] GDD (Sorteio da Mão) atualizado

## Notas da implementação

- Módulo novo `src/cards/archetypes.rs`: `Archetype { Death, Kill, Healing, Gold }`, o conjunto `Archetypes` (`with`, `add`, `has`) e as funções puras `card_archetype(card)`, `owned_archetypes(board, decrees, collection)` e `archetype_weight(card, owned, &CardBalance)`.
- A marca é o campo `CardDef.archetype: Option<Archetype>` (no máximo uma por carta, pelo tipo). Os construtores do catálogo preenchem `None`; a marca entra num ponto só, com `.marked(Archetype::X)` na entrada da carta em `CATALOG` (`src/cards/catalog.rs`). O teste `the_current_cards_carry_the_archetype_marks_of_the_spec` lista as cartas de cada Arquétipo e precisa receber as cartas novas dos tickets 08, 09 e 10.
- `owned_archetypes` percorre o catálogo e pergunta se o jogador tem cada carta marcada, pelo `CardKind`: construção (`board.count`), Melhoria (`board.upgrades`), Decreto (`decrees.count`), Poder (`collection.power_slot_of`) e Lendária (`board.has_legendary`, sem uso hoje: nenhuma Lendária tem marca). Carta nova desses tipos conta sem código a mais. Uma Melhoria transformada por Fusão continua contando (o Cemitério da Legião dos Mártires ainda dá Morte). Dádiva e "Expandir território" nunca dão Arquétipo.
- Número no `Balance`: `cards.archetype_weight = 2.0`.
- Mão: `Kingdom` ganhou o campo `decrees: &Decrees` e o método `archetypes()`; `Kingdoms` (em `cards/hand.rs`) ganhou `Res<Decrees>`. `deal_hand` calcula os Arquétipos uma vez por Mão e sorteia com `card_weight(card, board, owned, balance) = synergy_weight × archetype_weight`. Como o conjunto é calculado antes de sortear, uma carta que acabou de sair na Mão não pesa as seguintes.
- Decretos: `decree_weight(decree, owned, balance)` usa o mesmo `archetype_weight`; `draw_decree(pool, owned, balance, rng)`, `decree_options(owned, balance, rng)` e `draw_reward_decree(owned, balance, rng)` recebem o conjunto. `offer_decree_choice` e `deliver_reward` calculam `owned_archetypes` com o Tabuleiro, os Decretos e os Poderes do momento.
- A Rara garantida do prêmio (`with_rare_card`) continua sem peso nenhum: a spec não pede.
- O peso só redistribui a chance dentro de uma raridade; a participação por raridade e o contador de azar não mudam (os testes antigos passam sem alteração, e `an_owned_archetype_leaves_the_rarities_and_the_unmarked_cards_alone` mede isso). "Cartas sem marca não mudam" vale para o peso (sempre 1.0) e para as raridades sem carta do Arquétipo; numa raridade com cartas do Arquétipo, as sem marca saem um pouco menos, porque a soma dos pesos cresce.
- Testes por amostragem (20 000 Mãos ou ofertas, seed 42): Mão com Cemitério, com Usura ativa e com Cura divina num espaço; multiplicação dos dois pesos; escolha pós-elite; Decreto de prêmio (3/8 sem Arquétipo, 6/11 com Morte). Testes no `Sim` conferem a ligação nos três sorteios com `archetype_weight = 1e9`, em que o resultado deixa de depender de sorte.
- O bot não mudou: `PlanningView::kingdom()` só passou a entregar os Decretos que a visão já tinha.
