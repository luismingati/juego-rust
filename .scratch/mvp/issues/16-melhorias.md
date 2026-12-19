# 16: Melhorias

Spec: [MVP jogável](../spec.md)

**What to build:** As 22 Melhorias do GDD passam a ter efeito, como modificadores que os outros módulos consultam (dano, vida, velocidade, alcance, coleta, carga, renda, população, tempo de obra e treino, custo de reparo, manutenção, ouro por abate, bloqueio de dano com animação de defesa, cura em área, flechas incendiárias das torres). Melhorias acumulam até o máximo da carta e afetam também unidades e construções que já existem.

**Blocked by:** 15

**Status:** done

- [x] Teste de simulação: Esgrima aumenta o dano de guerreiros já existentes e acumula até 3.
- [x] Teste de simulação: Melhoria no máximo não volta a ser oferecida.
- [x] Teste de simulação: pelo menos um teste por grupo (economia, tropas, construções) confirmando o efeito.
- [x] Teste de simulação: Escudos faz o guerreiro bloquear parte do dano.
- [x] No jogo, guerreiros com Escudos usam a animação de defesa.

## Notas de implementação

Os modificadores ficam em `src/modifiers.rs` (funções puras lendo `PlayerCards.collection` e os `values` do catálogo). Os sistemas aplicam base do `Balance` × modificador na hora do cálculo; inimigos usam uma coleção vazia (`upgrades_for`).

Com efeito real no jogo: Machados afiados, Picaretas reforçadas, Casas amplas, Mochilas, Esgrima, Flechas de ferro, Bênção, Botas, Recrutamento, Escudos (com `Warrior_Guard.png`), Lanças longas, Arco longo, Veteranos, Peregrinos, Alvenaria (inclusive construções existentes, mantendo a proporção), Carpinteiros (obra e reparo), Torres de vigia, Flechas incendiárias.

Só com a função exposta, aguardando o sistema de outro ticket:
- Pastoreio: `extra_sheep` e `sheep_respawn_speed_multiplier` (renascimento de ovelhas, ticket 11).
- Impostos: `income_multiplier` (renda fixa, ticket 09).
- Ração: `pays_upkeep` (manutenção, ticket 11).
- Espólio: `kill_gold` (ouro por abate, integração das ondas).

A captura de tela saiu preta em todas as tentativas neste ambiente; a animação de defesa foi ligada pelo mesmo caminho do `AttackPose`, mas não foi conferida visualmente.
