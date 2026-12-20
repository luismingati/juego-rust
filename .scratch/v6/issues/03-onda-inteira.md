# 03: A Onda entra inteira por uma única entrada

**What to build:** a Onda deixa de chegar em Investidas. Todos os inimigos da rodada entram juntos pela única entrada da direita. Acabam o atraso entre Investidas e as entradas extras liberadas por rodada ou pelo Brasão III. A prévia da Onda para de falar em entradas. O Brasão III passa a dar +25% de unidades na Onda, e o texto do Conselho muda junto.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] O plano da Onda é uma lista única de inimigos, sem Investidas, atrasos nem pontos de entrada; todos surgem juntos pela entrada da direita no início da Batalha
- [x] Prévia da Onda sem menção a entradas
- [x] Brasão III: "+25% de unidades na Onda" (valor no balanço dos Brasões), com teste no `Sim` comparando o número de inimigos com e sem o Brasão
- [x] Testes do sorteio da Onda (Facção, Papéis, elites, chefe) continuam valendo para a lista única
- [x] Termo "Investida" removido do código (identificadores) e dos textos

## Notas da implementação

- `WavePlan` agora guarda `enemies: Vec<EnemySpec>`; saíram `Assault`, `split_into_assaults`, `active_spawn_points`, `assault_entry_delay`, `admit_assault` e os campos `spawn_point_unlock_rounds`, `units_per_assault`, `assault_interval_secs` e `max_alive_enemies` do `WaveBalance`. Sem Investidas, o limite de inimigos vivos também saiu: a Onda entra inteira.
- `WaveSchedule` virou `{ plan, released }`; o sistema `release_wave` solta a Onda inteira no primeiro passo da Batalha por `spawn_wave_enemies`, na entrada única `ENTRY_TILE` (36, 10). A mensagem `AssaultSpawned` virou `WaveArrived`.
- Brasão III: `CrestBalance.wave_units_bonus` = 0,25 vira `WaveBalance.unit_multiplier`. Depois da compra pelo orçamento, `plan_wave_for` acrescenta `round(n × 0,25)` cópias sorteadas dos inimigos comprados (sem o chefe), antes do sorteio de Papéis. O `total_points` conta as cópias, então o Vazamento e o ouro por abate seguem os inimigos reais.
- Prévia: saiu a linha "Entra pelo …"; fica uma única seta na entrada da direita.
- A demo `fronts` saiu junto (dependia das duas entradas do Brasão III) e o `CLAUDE.md` deixou de citá-la. `wall` e `clash` ficam para o ticket 04.
- Identificadores com "assault" nos arquivos da IA da v4 (`fronts.rs`, `enemy_line.rs`, `troops.rs`) viraram "threat"/"block"; esses arquivos saem no ticket 04. A Especialização "Investida" do lanceiro é outro conceito e continua.
