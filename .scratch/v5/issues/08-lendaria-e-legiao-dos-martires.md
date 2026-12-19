# 08: Raridade Lendária e a primeira Fusão (Legião dos Mártires)

**What to build:** o caminho completo de uma Fusão, com a Legião dos Mártires. Com um Cemitério no Tabuleiro e o Decreto Morte explosiva ativo, a próxima Mão traz a Lendária garantida como 4ª carta, revelada por último com suspense: tremor da carta, feixe roxo e tremor de câmera.
- Trocar a Mão mantém a Lendária.
- Se a Batalha começar sem ela ser jogada, ela sai da Mão e passa a ter chance alta de voltar em cada Mão seguinte, enquanto a receita continuar completa.
- Ela custa mais que uma Rara e só pode ser jogada sobre um Cemitério. Jogada, transforma o Cemitério: as tropas no Anel passam a voltar até 3 vezes por Batalha.
- Cada Lendária sai no máximo uma vez por run.
- A Lendária nunca sai no sorteio normal de raridade nem mexe no contador de azar (ADR 0001).

**Blocked by:** 01 (Revelação da Mão)

**Status:** done

- [x] `Rarity` ganha Lendária, fora do sorteio de raridade e do contador de azar; testes de participação por raridade continuam valendo
- [x] Tabela de Fusões (Lendária, Ingredientes, Ingrediente transformado), já com as 5 receitas
- [x] Função pura das receitas completas e das que estão a exatamente 1 Ingrediente; construção como Ingrediente exige nível 3 e, se tiver Especialização, qualquer uma; testes
- [x] Estado da run por Fusão (oferecida, jogada)
- [x] Função pura da oferta: garantida na primeira Mão depois de completar, chance do `Balance` depois disso, no máximo uma por Mão, nunca depois de jogada; testes
- [x] A Lendária entra como carta extra na Mão e é preservada na troca de Mão
- [x] Preço da Lendária no `Balance`, acima da Rara
- [x] Carta Legião dos Mártires (Melhoria Lendária) jogável só sobre um Lote com Cemitério; os Lotes válidos ficam destacados
- [x] Teste no `Sim`: completar a receita faz a próxima Mão ter 4 cartas, sendo uma a Lendária
- [x] Teste no `Sim`: trocar a Mão mantém a Lendária, começar a Batalha a retira, e depois de jogada ela nunca mais aparece na run
- [x] Teste no `Sim`: depois da Legião, uma tropa no Anel volta mais de uma vez na mesma Batalha
- [x] Teste no `Sim`: a Lendária é recusada num Lote sem Cemitério
- [x] Visual roxo da Lendária (brilho da carta, igual às Relíquias Lendárias) e suspense da revelação
- [x] O Cemitério transformado fica diferenciado no Tabuleiro e na Ficha
- [x] Demo `legendary` (Mão com a Lendária revelada)

**Notas da implementação:**
- `cards/fusions.rs`: `Fusion` (5), tabela `RECIPES` (Lendária, Ingredientes, Ingrediente transformado), `fusion_progress` (completas e a 1 Ingrediente, com o que falta), `transformable_lots`, `FusionRecord` (oferecida/jogada por Fusão, zerado no `RunSetup`) e `legendary_offer` (garantida na 1ª Mão, depois `cards.legendary_return_chance` = 0,3, uma por Mão, nunca depois de jogada).
- `Rarity::Legendary` e `CardKind::Legendary(Fusion)`; o tipo exibido vem do Ingrediente transformado. As 5 cartas já estão no catálogo, com preço `prices.legendary` = 80 (Rara mais cara: 50). Só a Legião tem efeito; Chuva eterna, Fortaleza, Catedral e Tesouro já são oferecidas e gravadas na construção (`Construction.legendary`), mas os efeitos ficam para os tickets 09 e 10.
- A Lendária entra como carta extra no fim da Mão (`Hand::legendary`); a troca de Mão a preserva, e sem Lendária na Mão a troca também pode oferecer uma.
- O Tabuleiro guarda a Melhoria como `PlacedUpgrade { kind, legendary }`; `Board::transform` grava a Lendária em Melhoria ou construção. Legião: `upgrades.legion_revives` = 3 no lugar do 1 do Cemitério.
- Visual: brilho roxo (`LEGENDARY_PURPLE`, o roxo das Relíquias Lendárias), feixe roxo (`CardPose::beam`) e tremor de câmera único (`HandReveal::bursts_between`) quando a Lendária desvira; Cemitério transformado com placa roxa e nome "Legião dos Mártires" no Tabuleiro e na Ficha.
