# 09: Lendárias Chuva eterna e Fortaleza de ferro

**What to build:** duas Fusões de construção.
- **Chuva eterna** (Arquearia nível 3 + Farol): cada disparo da Arquearia vira uma rajada de 3 flechas.
- **Fortaleza de ferro** (Quartel nível 3 + Muralha): os guerreiros devolvem parte do dano recebido a quem os atacou.

A construção transformada mantém Nível, Aprimoramento e Especialização e soma o efeito Lendário. Ela fica diferenciada no Tabuleiro e aparece na Ficha. Com mais de uma construção que serve de Ingrediente, só os Lotes válidos ficam destacados e o jogador escolhe onde jogar.

**Blocked by:** 08 (Raridade Lendária e a primeira Fusão), 05 (Aprimoramento das construções de tropa e da Torre)

**Status:** done

- [x] Cartas Chuva eterna e Fortaleza de ferro (Construção Lendária); números no `Balance`
- [x] Jogar sobre o Ingrediente grava a Lendária na construção, mantendo Nível, Aprimoramento e Especialização; teste
- [x] Teste no `Sim`: uma Arquearia com Chuva eterna dispara 3 flechas por ataque
- [x] Teste no `Sim`: quem ataca um guerreiro da Fortaleza de ferro sofre dano de volta
- [x] Com duas Arquearias nível 3, a Lendária só pode ser jogada nelas, e o jogador escolhe qual
- [x] Construção transformada diferenciada no Tabuleiro e na Ficha

**Notas da implementação:**
- `board/legendaries.rs` (`LegendariesPlugin`): `equip_legendary` dá aos membros do Esquadrão de uma construção transformada `Volley` (Chuva eterna) ou `Thorns` (Fortaleza de ferro). Números em `balance.constructions.legendaries` (`LegendaryBalance`): 3 flechas, flechas extras com 0,8 do dano, 40% do dano devolvido.
- Chuva eterna: cada disparo do arqueiro gera mais 2 flechas, nos inimigos vivos mais próximos dentro do alcance (`volley_targets`); sem outros inimigos, repetem o alvo.
- Fortaleza de ferro: `reflect_hits` lê os `Strike` e tira `reflected(dano, fração)` da vida de quem bateu, direto (não gera novo `Strike`, então não há eco).
- Jogar a carta e escolher o Lote já vinham do 08 (`transformable_lots`/`valid_lots`); testes novos cobrem duas Arquearias nível 3 e a preservação de Nível, Aprimoramento e Especialização.
- Visual: construção transformada com tom roxo (`building_tint`), fita roxa com o nome da Lendária no lugar do nível (`board_badge`) e nome da Lendária no título da Ficha.
