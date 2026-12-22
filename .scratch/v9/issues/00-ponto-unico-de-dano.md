# 00: Ponto único de dano

**What to build:** um prefactor sem mudança de comportamento. Hoje só os acertos comuns passam pela defesa do alvo; Poderes, explosões e o Golpe de misericórdia descontam a vida direto. Todo dano causado a um inimigo passa a entrar por um mesmo ponto, que sabe o valor, a origem (tropa, Torre, Torreão, Poder ou reação) e o alvo. É esse ponto que as Doutrinas de "dano de todas as fontes" (Fornalha, Alarme) e a Façanha de maior golpe vão usar.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Todo dano a um inimigo (acerto de tropa, Torre, Torreão, Poderes, Morte explosiva, Retribuição, Golpe de misericórdia e dano em área das Especializações) entra por um único ponto
- [x] O ponto recebe valor, origem e alvo, e aplica as reduções que cada tipo de dano já sofre hoje (a Blindada não reduz Poderes; o Guardião reduz tudo)
- [x] A perda de vida da Exaustão continua fora dele
- [x] O ponto aceita um multiplicador de dano recebido por alvo, que hoje vale sempre 1
- [ ] Nenhum número do jogo muda: o relatório do bot com as mesmas seeds e políticas sai idêntico ao de antes, e isso fica registrado nas notas (a conta do dano não mudou e isso foi medido, mas o relatório da versão entregue não sai idêntico: registrar a mensagem `DamageDealt` já basta para as runs do bot tomarem outro caminho; ver "Comparação do bot" nas notas)
- [x] A autoria do abate, o relatório da Batalha e o ouro por abate continuam iguais
- [x] Os testes atuais passam sem mudar o que verificam

## Notas da implementação

- **O ponto único** é `Defenses::suffer(victim, hit, &mut ledger) -> f32`, em `src/units/damage.rs`. `Defenses` é um `QueryData` (vida, Escudo, time, multiplicador e as reduções do alvo): quem causa dano põe `Defenses` na própria consulta em vez de `&mut Health`, monta um `Hit` e chama `suffer`. O retorno é o que chegou à vida. Nenhum sistema de regra desconta mais `health.current` na mão, fora a Exaustão (`exhaust_armies`), que continua de fora de propósito.
- **`Hit`** leva valor, origem (`DamageOrigin::{Troop, Tower, Keep, Power, Reaction, Unknown}`; `Keep` é o Torreão) e quais reduções encontra. Cada construtor guarda o que aquele tipo de dano já sofria:
  - `Hit::strike(valor, origem, arma)`: acertos de tropa, Torre e Torreão, respingo das Flechas de fogo e das perfurantes. Guarda (Guarda real, Guardião), Blindada se a arma atira flechas, bloqueio dos Escudeiros e Escudo. `Attackers::strike(atacante, valor)` monta um destes a partir da entidade que atacou.
  - `Hit::piercing(valor, origem)`: só a Guarda. É o dano extra dos Caçadores (origem do atacante) e o golpe devolvido pela Fortaleza de ferro (`Reaction`).
  - `Hit::power(valor)`: Poderes e Incêndio. Só a Guarda; a Blindada não reduz.
  - `Hit::blast(valor, time_do_alvo)`: Morte explosiva, Retribuição e a explosão da Vingativa. Escudo sempre; Guarda só quando o alvo é inimigo, como já era.
  - `Hit::mercy_blow(valor, arma)`: Guarda, Blindada conforme a arma do primeiro abate e bloqueio; sem Escudo.
- **Multiplicador de dano recebido por alvo**: componente `Vulnerability(f32)` no alvo. Sem o componente vale 1; com ele, o valor do acerto é multiplicado antes de qualquer redução, para todo tipo de `Hit`. Nada no jogo o insere ainda. Fornalha e Alarme só precisam pôr e tirar o componente no inimigo; como é um componente só, se as duas marcas puderem cair no mesmo inimigo, quem implementar a segunda decide como combinar (o ponto lê um número).
- **Como ler valor e origem de um acerto**: cada `suffer` escreve a mensagem `DamageDealt { target, team, origin, amount }`. `amount` é o dano depois das reduções e do Escudo, sem cortar pela vida que restava (a vida fica negativa, como antes). `team` é o time do alvo, para filtrar "dano a um inimigo" sem consultar a entidade, que pode já ter sido removida no `Cleanup`. Leia com `MessageReader<DamageDealt>` em `GameSet::Combat` depois de quem causa o dano, ou em `Cleanup`. A autoria por Lote não vai na mensagem: continua em `KillClaim`/`LastAttacker`/`BattleReport`, que não mudaram.
- Armadilhas para o ticket 14 (maior golpe): o dano extra dos Caçadores sai como uma segunda `DamageDealt` do mesmo acerto (origem `Troop`); o Incêndio publica um acerto minúsculo por passo e por inimigo; golpes de inimigos contra tropas e construções também passam pelo ponto (`team` diferente de `Some(Team::Enemy)`); flecha de arqueiro que morreu antes de ela chegar sai com origem `Unknown`, porque a origem é lida da entidade do atirador na hora do acerto (a redução já era calculada assim e não mudou).
- `withstood` saiu de `damage_guard.rs`: quem só encontra a Guarda agora é `Hit::piercing`. `guarded_damage` e `unblocked` continuam sendo as contas puras, chamadas só por `Hit::past_armor`.
- A autoria do abate, o relatório da Batalha e o ouro por abate não foram tocados: `record_strikes` continua lendo `Strike`, e os `KillClaim` continuam sendo postos nos mesmos lugares.
- **Comparação do bot** (`--runs 60 --policy todas --crest 0 --seed 1`, em release; relatórios fora do repositório). Três medidas contra a `v9` pura:
  1. Tudo deste ticket, menos a mensagem `DamageDealt` (sem `add_message` e sem escrever nela): relatório **idêntico byte a byte** ao de antes. Ou seja, passar todo dano por `suffer`, com `Hit`, `Vulnerability` e as consultas novas, não muda nenhum número.
  2. O mesmo código da medida 1 mais só a linha `app.add_message::<DamageDealt>()`, ainda sem ninguém escrever nem ler: o relatório **muda** (as mesmas seeds dão outras runs; por exemplo 596 Batalhas viram 593).
  3. A versão entregue (mensagem registrada e escrita): relatório idêntico byte a byte ao da medida 2.
  Conclusão: a diferença da versão entregue vem inteira de existir um recurso a mais no `World`, não de regra de dano. O mesmo binário rodado duas vezes dá o mesmo relatório, então a run continua determinística por seed; o que não se sustenta é comparar relatórios entre versões que diferem em um recurso ou mensagem registrados. No Bevy 0.20 cada recurso é uma entidade, então um recurso novo desloca os índices das entidades; não foi investigado qual sistema do jogo é sensível a isso (a ordem por `Entity` em `separation.rs` foi olhada e não deveria mudar com um deslocamento uniforme). **Vale para os próximos tickets**: qualquer um que registre mensagem ou recurso novo vai mudar o relatório do bot com as mesmas seeds, mesmo sem mexer em número; a comparação justa é estatística, ou feita como na medida 1.
- Testes novos em `src/units/damage.rs` (regras de cada `Hit` com números fechados, e no `Sim` a mensagem publicada por tropa, Torre, Torreão, Poder, explosão, Golpe de misericórdia, Caçadores e Fortaleza de ferro) e em `exhaustion.rs` (a Exaustão não publica acerto). Nenhum teste antigo mudou o que verifica; `powers.rs` só ganhou um `use` no módulo de testes.

