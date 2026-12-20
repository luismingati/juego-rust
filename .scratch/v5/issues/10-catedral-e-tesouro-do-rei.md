# 10: Lendárias Catedral e Tesouro do Rei

**What to build:** mais duas Fusões de construção.
- **Catedral** (Monastério nível 3 + Altar): um pulso periódico cura todas as tropas.
- **Tesouro do Rei** (Mercado nível 3 + Tesouraria + Usura): os Juros ficam sem teto.

A construção transformada mantém Nível, Aprimoramento e Especialização, e os Decretos usados como Ingrediente continuam ativos.

**Blocked by:** 08 (Raridade Lendária e a primeira Fusão), 05 (Aprimoramento das construções de tropa e da Torre)

**Status:** done

- [x] Cartas Catedral e Tesouro do Rei (Construção Lendária); números no `Balance`
- [x] Teste no `Sim`: a Catedral cura tropas feridas longe do Monastério
- [x] Teste da função de Juros: com o Tesouro do Rei, os Juros passam do teto
- [x] A Usura continua ativa depois do Tesouro do Rei
- [x] Pulso da Catedral visível (efeito de cura do pacote)
- [x] Construção transformada diferenciada no Tabuleiro e na Ficha

**Notas da implementação:**
- As cartas já vinham do 08; os números novos ficam em `balance.board.cathedral` (`CathedralBalance`: pulso a cada 5 s, +40 de vida).
- `board/cathedral.rs`: `advance_pulse` (função pura) e `pulse_cathedral`, que cura toda tropa aliada ferida em qualquer lugar do mapa quando há Catedral (`Board::has_legendary`); o relógio zera ao entrar na Batalha. A view põe o `Heal_Effect` do Monge em cada tropa curada (mensagem `CathedralHealed`).
- Tesouro do Rei: `treasure_interest_cap(board, cap)` em `rounds/mod.rs` troca o teto por `u32::MAX`; envolve o teto já somado (Decretos + Linhagem) nos Despojos e na barra de ouro. `RelicEffects::interest` soma o teto da Bolsa do usurário com `saturating_add`. Nada mexe nos Decretos, então a Usura continua ativa (teste no `Sim` vai até os Despojos e confere Juros acima do teto).
- Visual: construção transformada ganha tom roxo no sprite (`building_tint`) e o nome da Lendária na fita ("III · Catedral"), no lugar da Especialização; a Ficha mostra a Lendária no título ("Tesouro do Rei · Mercado · Nível 3"). Serve também para a Chuva eterna e a Fortaleza (09).
