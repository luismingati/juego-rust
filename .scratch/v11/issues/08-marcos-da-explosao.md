# 08: Marcos da Explosão

**What to build:** a Explosão atordoa com 5 cópias, dobra o raio com 10 e detona em cadeia com 20.

**Blocked by:** 04 (Marcos na tela e os da Chuva de flechas)

**Área de código:** cards, units, ui, documentação

**Status:** done

- [x] Com 5 cópias, atordoa por 1,5 s quem sobrevive; o Chefe continua imune
- [x] Com 10, o raio dobra, também na mira
- [x] Com 20, quem morre na Explosão explode com metade do dano dela e pode continuar a cadeia, pela fila de reações e dentro do teto dela por quadro. Cada explosão da cadeia causa esse mesmo dano, sem cortar pela metade de novo
- [x] A cadeia conta para a Façanha Maior cadeia como a da Morte explosiva
- [x] Um cenário no `Sim` por marco, com 1 cópia a menos e com a cópia do marco, e um que mostra a cadeia respeitando o teto por quadro
- [x] Os marcos aparecem na carta e no painel; GDD atualizado

## Notas da implementação

- **Cadeia**: quem morre leva o componente `PowerBlast` (dano e raio). `detonate_the_fallen` lê `EnemyKilled` e põe `DeathTrigger::PowerBlast` na fila de reações; a explosão marca do mesmo jeito quem ela mata. São 6 por passo, divididas com Brasa, Estopim, Morte explosiva e fogo espalhado, e o que passa de 256 pendentes se perde.
- **Dano de Poder**: a cadeia usa `Hit::power`, então respeita o Peso do ouro e ignora Escudo e Bloqueio, como a Explosão. Por isso conta também para a Façanha Maior golpe.
- **Maior cadeia**: cada uso com 20 cópias abre uma cadeia, e as mortes diretas contam nela. Com menos de 20 não há cadeia, e a Explosão conta como antes.
- **Atordoamento**: `CastField::stun`, que poupa o Chefe e nunca encurta um atordoamento maior. O marco de 10 do Vendaval pode usá-lo.
- O raio dobrado vale na mira, no uso e no efeito visual, por `reach.rs`.
- Conferido em captura, com cenas provisórias: a área dobrada, a cadeia em campo, a nota do painel e a carta com um e com dois marcos. O texto do marco de 20 é "Quem morre explode", para caber numa linha da nota.
