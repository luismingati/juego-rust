# 05: Chefes: Conquistador e Guardião

**What to build:** o Chefe deixa de ser sempre o mesmo. Ele é sorteado, anunciado 3 rodadas antes com nome e regra, e tem cor e tamanho próprios. Este ticket cria o conceito e entrega os dois primeiros: O Conquistador (lanceiro que fica furioso com metade da vida) e O Guardião (guerreiro que recebe metade do dano com escolta por perto).

**Blocked by:** 02 (Inimigo separado do sprite), 04 (Revanche do Chefe)

**Status:** done

- [x] O Chefe é sorteado ao ser anunciado, 3 rodadas antes, e nunca repete o anterior; mesma seed, mesmo Chefe
- [x] A prévia mostra nome, regra e em que dia ele chega
- [x] Abaixo de 50% da vida, o Conquistador ganha 50% de cadência e 30% de velocidade; numa revanche abaixo disso, já começa furioso
- [x] O Guardião recebe metade do dano, inclusive de Poderes, com ao menos 1 inimigo da escolta a até 3 tiles, e dano cheio sem ela
- [x] Ao cair o Chefe, a escolta foge: não ataca, não paga ouro e não conta como abate
- [x] Cada Chefe tem nome, tingimento e escala reconhecíveis no meio da luta
- [x] Números no `Balance`; demo de captura de cada Chefe; GDD atualizado

## Notas da implementação

- `src/rounds/bosses.rs`: `Boss` (`ALL`, `kind`, `role`, `name`, `rule`), `BossBalance` em `WaveBalance::bosses`, `draw_boss` e os sistemas das regras. `EnemySpec::boss` virou `Option<Boss>`; use `is_boss()` para saber se é Chefe e `EnemySpec::boss(Boss::...)` para criar.
- Chefe novo (06): variante e `ALL`, um braço em `kind`, `role`, `name`, `rule` e `BossBalance::modifiers`, um `Look` em `EnemyLooks` e o sistema da regra.
- `BossHistory::current` é o Chefe anunciado ou pendente, até cair; `previous` é o último que caiu. `BossHistory::announce` sorteia e é chamado ao montar o Espólio e ao entrar no Planejamento. O calendário leva o Chefe em `CalendarRound::boss`, já desde o aviso: para saber se ele está na Onda, cheque também `kind.brings_a_boss()`.
- Regra nova do calendário em `WaveBalance::boss_rest_rounds`; o aviso, em `boss_notice_rounds`. Queda na 17 dá só 2 dias de aviso, a partir do respiro.
- Guardião: `DamageGuard` entra e sai conforme a escolta. Poderes, explosões, o Reflexo da Fortaleza de ferro e o bônus contra Sitiantes passaram a respeitar a guarda. Nas explosões, só do lado inimigo: a guarda das tropas contra a Vingativa ficou como estava.
- Fuga: `src/units/flight.rs`. Quem foge perde o `Health`, e com isso deixa de ser alvo, de atacar, de pagar e de contar; ganha velocidade para a fuga aparecer na câmera lenta.
- Vida e dano do Guardião (20× e 4×) são um ponto de partida; o ticket 14 ajusta.
- Demos `conqueror` e `guardian` (no lugar de `boss`) e `boss-notice`. Os ícones da prévia diminuíram para a regra caber sem cobrir a Mão.
