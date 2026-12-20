# 06: Aprimoramento de Mercado e Alojamento

**What to build:** Mercado e Alojamento também oferecem Aprimoramento no nível 2.
- Mercado: +renda · +2 no teto de Juros · +1 ouro por abate.
- Alojamento: +1 tropa a mais · área em Anel no lugar da Cruz · vizinhos +10% vida.

Os efeitos de economia aparecem no Espólio. A área em Anel passa a afetar os 8 Lotes em volta e aparece no destaque e na Ficha.

**Blocked by:** 05 (Aprimoramento das construções de tropa e da Torre)

**Status:** done

- [x] Conjuntos e valores no `Balance`
- [x] Renda, teto de Juros e ouro por abate entram nos cálculos de economia; testes das funções puras
- [x] O Alojamento com área em Anel afeta os 8 vizinhos; teste da área
- [x] O bônus de vida dos vizinhos entra no Esquadrão vizinho e aparece na Ficha dele
- [x] Teste no `Sim`: um Mercado com +renda rende mais ouro no Espólio

**Notas da implementação:**
- `board/refinements.rs`: variantes Rota comercial (+10 de renda), Cofre real (+2 no teto de Juros), Prêmio por cabeça (+1 ouro por abate), Beliches (+1 tropa nos vizinhos), Vizinhança (área em Anel) e Enfermaria (+10% de vida nos vizinhos); valores em `RefinementBalance` (`market_income`, `interest_cap`, `kill_gold`, `house_troops`, `neighbor_health`).
- Economia: `market_income` soma `refinement_income`; `refined_interest_cap` entra no teto de Juros do Espólio e do HUD; `refined_kill_gold` soma por abate (depois do Espólio de guerra) em `pay_kill_gold`. Os valores aparecem nas linhas Mercado, Juros e abates do Espólio.
- Alojamento: `house_shape`/`house_area` (Cruz ou Anel), `houses_affecting`, `housing_troops` (substitui `houses_around`) e `housing_health`, que entra em `construction_boost` só para construções de tropa (a Torre não recebe).
- Ficha: o Alojamento lista Tropas e Enfermaria (Vida) no Esquadrão vizinho, e a Ficha do próprio Alojamento destaca a sua área (`BuildingSheet.area`). Na Mão, a carta de Alojamento destaca a Cruz, ou o Anel se o Alojamento do Lote já o tiver.
