# 05: Aprimoramento das construções de tropa e da Torre

**What to build:** quando Quartel, Lançaria, Arquearia, Monastério ou Torre chegam ao nível 2, o jogo sorteia 2 entre os 3 Aprimoramentos daquela construção e abre a tela de escolha. Enquanto a escolha estiver pendente, a Batalha fica bloqueada. O par sorteado fica guardado na construção e não muda se a tela fechar ou se o Tabuleiro mudar. O bônus escolhido aparece no Esquadrão ou na Torre a partir da Batalha seguinte, e também na Ficha.

Conjuntos (tabela do GDD):
- Quartel: +1 tropa · +20% vida · +Peso
- Lançaria: +1 tropa · +20% dano · +15% alcance
- Arquearia: +1 tropa · +20% cadência · +20% alcance
- Monastério: +1 monge · +25% cura · +20% alcance
- Torre: +20% dano · +20% cadência · +20% alcance

**Blocked by:** 02 (Tela de escolha genérica), 04 (Ficha de Construção)

**Status:** done

- [x] Conjuntos de Aprimoramento por construção e valores no `Balance`
- [x] Sorteio de 2 distintos do conjunto da construção, com o gerador da run, ao chegar ao nível 2; função pura testada
- [x] Construção de nível 2 ou mais sem Aprimoramento fica pendente e bloqueia a Batalha; se houver também Especialização pendente, o Aprimoramento vem antes
- [x] Escolha por mensagem, como a de Especialização; a tela genérica mostra as 2 opções
- [x] Teste no `Sim`: chegar ao nível 2 deixa a escolha pendente, a Batalha fica bloqueada, e escolher libera a Batalha e aplica o bônus ao Esquadrão
- [x] Teste no `Sim`: o par sorteado não muda entre quadros nem com mudanças no Tabuleiro
- [x] Bônus aplicado nos mesmos cálculos de atributo do Esquadrão e da Torre
- [x] A Ficha mostra o Aprimoramento e o soma na linha do atributo
- [x] Demo `refine` (tela de Aprimoramento aberta)

**Notas da implementação:**
- `board/refinements.rs`: `Refinement` (Reforço, Armadura, Muralha de escudos, Fio afiado, Ritmo, Alcance longo, Fé), `refinement_set(kind)` (Mercado e Alojamento ainda `None`: o 06 acrescenta variantes e conjuntos ali), `roll_refinements`, valores em `balance.board.refinements` (`RefinementBalance`; Peso +2, alcance da Lançaria 0,15).
- `Construction.refinement: RefinementSlot { Unoffered, Offered([_; 2]), Chosen(_) }`. O par é sorteado com o `GameRng` quando a construção chega ao nível 2 (`level_up` na jogada de carta e nas teclas de debug, `offer_refinement` na Pedra angular) e fica guardado na construção; mover, subir ao 3 ou transformar não mudam o par. Construções criadas direto em nível 2+ (testes, demos) ficam `Unoffered` e não bloqueiam.
- `pending_decision(board)` devolve `PendingDecision::{Refinement, Specialization}` (Aprimoramento primeiro); `battle_blocked`, o Mover e a dica da Mão usam isso (`PendingDecision::hint`).
- Efeito: `construction_boost` soma Melhorias e Aprimoramento e alimenta `squad_for`, a Torre e a Ficha; `refinement_troops` entra no tamanho do Esquadrão. `UpgradeBoost` ganhou `weight` (usado em `boosted_weight` no choque) e `plus`. A Ficha mostra o nome no título e soma na linha do atributo (novos atributos Peso e Cura).
- Tela: `ui/refinement_view.rs` é o produtor, roda depois de `SpecializationOfferSet`; a Especialização não oferece nem aceita escolha enquanto houver Aprimoramento pendente. Demo `refine` (Arquearia com Ritmo/Alcance longo).
