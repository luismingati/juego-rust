# 12: Ondas completas

Spec: [MVP jogável](../spec.md)

**What to build:** A onda simples dá lugar às ondas do GDD: facções por cor (vermelha, amarela, roxa, preta), tipos entrando aos poucos (os ainda não implementados são substituídos por guerreiros até o ticket de unidades), orçamento de pontos por rodada com elites nas rodadas 5 e 10 e respiros nas 6, 11 e 14, vida crescente por rodada, elites pretas com mais vida e dano, 3 pontos de surgimento ativados aos poucos com respingo ao sair da água, entrada em grupos espaçados, teto de inimigos vivos e ouro por abate proporcional aos pontos. A prévia da onda é gerada no início da Preparação, mostrada no HUD (facção, tipos, quantidades, pontos de entrada, destaque de elite) e é exatamente a onda do Cerco.

**Blocked by:** 09

**Status:** done

- [x] Testes unitários: orçamento por rodada, regras de elite e respiro, pontos de surgimento ativos por rodada, composição dentro do orçamento.
- [x] Teste de simulação: a onda do Cerco corresponde à prévia.
- [x] Teste de simulação: a onda entra em grupos espaçados e respeita o teto de inimigos vivos.
- [x] Teste de simulação: abater um inimigo dá ouro proporcional aos pontos.
- [x] No jogo, os inimigos saem da água com respingo e a prévia aparece no canto do HUD.
