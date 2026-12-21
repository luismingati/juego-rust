# Juego

Jogo 2D medieval de construção de reino com cartas e batalhas automáticas, em Rust + Bevy 0.20, usando os assets do Tiny Swords (Free Pack) em `assets/tiny_swords/`.

## Regras

- **Sem comentários no código.** Nada de `//`, `///` ou `//!`, nem em testes, nem no `Cargo.toml`. Nomes claros e funções pequenas substituem comentários. Única exceção: algo extremamente importante que o código não consegue expressar sozinho (ex.: workaround de bug da engine). Na dúvida, não comente.
- Conversa e documentação em pt-BR; identificadores de código em inglês.
- Cada assunto é uma pasta em `src/` (`core`, `world`, `units`, `economy`, `buildings`, `board`, `rounds`, `cards`, `meta`, `ui`, e `bot`, que não tem plugin: só funções puras e o condutor do `Sim`); o `mod.rs` expõe um plugin de lógica e um de view (ex.: `EconomyPlugin` e `EconomyViewPlugin`) que agregam os plugins dos arquivos da pasta, e o `game.rs` registra só esses agregadores. A view de cada assunto fica na pasta dele.
- Lógica pura (cálculos, regras) em funções livres com testes unitários no próprio arquivo; sistemas Bevy ficam finos.
- Antes de concluir uma mudança: `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando.
- Commits no formato `<tipo>: <descrição>` (feat, fix, refactor, docs, test, chore, perf).

## Comandos

```sh
cargo run
cargo test
cargo clippy --all-targets
JUEGO_SCREENSHOT=/tmp/shot.png cargo run
JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_DEMO=wave JUEGO_ZOOM=2 cargo run
JUEGO_OFFSCREEN=1 JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_DEMO=victory cargo run
JUEGO_PROFILE=/tmp/perfil.txt cargo run
JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_DEMO=horde cargo run --release
cargo run --release --features sim --example balance_bot -- --runs 1000 --policy todas --crest 0 --out .scratch/v7/relatorio.txt
```

A Batalha começa pela Formação: ninguém ataca, nem as torres, até o Grito (todos formados ou 8 s de jogo). Unidades criadas avulsas no `Sim`, no sandbox ou durante a luta não formam e lutam direto.

O bot de balanceamento (`src/bot/`, comando `examples/balance_bot.rs`) joga runs inteiras no `Sim`, sem janela e sem disco, e imprime um relatório por política: taxa de vitória, histograma da rodada de derrota, vida do castelo e ouro guardado ao apertar "Batalhar" por rodada e taxa de escolha por carta. Argumentos, todos opcionais: `--runs N` (100), `--policy aleatoria|gulosa|poupadora|todas` (todas), `--crest N` (0), `--seed N` (primeira seed, 1; as runs usam seeds seguidas), `--threads N` (núcleos da máquina) e `--out ARQUIVO` (salva o relatório além de imprimir). A mesma seed com a mesma política dá sempre a mesma run. O `Sim` e o bot só são compilados em teste ou com a feature `sim`, por isso o comando pede `--features sim`; o `cargo run` continua abrindo o jogo e o `cargo test` não roda o comando. A linha de base da v7 está em `.scratch/v7/baseline.txt`.

O jogo abre no Conselho (assunto `meta`); "Começar" inicia a run e "Jogar de novo" volta ao Conselho. O Perfil fica em `JUEGO_PROFILE`, senão em `~/Library/Application Support/juego/perfil.txt` (ou o diretório de dados do sistema), senão em `perfil.txt`. Testes (`Sim`) e capturas usam Perfil em memória e nunca tocam o disco; para jogar sem mexer no seu Perfil, aponte `JUEGO_PROFILE` para outro arquivo. Com `JUEGO_SCREENSHOT`, só a demo `council` passa pelo Conselho; as outras começam direto na run.

O modo `JUEGO_SCREENSHOT` salva uma captura e fecha o jogo; use para conferir mudanças visuais. No macOS a captura às vezes sai preta (tela bloqueada): rode de novo ou use `JUEGO_OFFSCREEN=1`, que renderiza numa imagem fora da janela. Demos: `JUEGO_DEMO=council|combat|units|tower|wave|battle|chain|conqueror|guardian|huntress|prophet|boss-notice|spoils|hand|upgrades|refine|specialize|move|speed|discard|powers|pause|victory|defeat|tribute|sheet|reveal|sheet-building|legendary|legendary-board|fusion-hint|charge|horde|empowered|traits|reserve|full-hand|elite-choice|shield|works|exhaustion|levels|reign-end|reign-pause|rematch|crowded-rematch|crowded-notice|trait-choice|permanent-traits|reign-spoils` (`works` abre as Obras no Castelo, com uma de cada comprada; `battle` monta o Tabuleiro e captura em plena Batalha, com números de dano; `hand` mostra a Mão com uma carta selecionada e outra que sobe nível; `chain` mostra Decretos ativos e uma explosão em cadeia da Morte explosiva; `conqueror`, `guardian`, `huntress` e `prophet` mostram o Chefe com a escolta lutando contra guerreiros (a Caçadora mira os arqueiros atrás deles, e o Profeta já chamou reforços); `boss-notice` mostra a prévia do dia 12 com o anúncio do Guardião; `move` mostra o fantasma de uma construção sendo movida; `refine` abre a escolha de Aprimoramento de uma Arquearia; `specialize` abre a escolha de Especialização; `speed` acelera a Batalha a 4×; `discard` abre o descarte do 5º Poder; `council` abre o Conselho com um Perfil de exemplo; `victory` mostra a tela de Vitória com "Continuar reinando" e "Encerrar"; `reign-end` mostra a tela final de um Reinado que caiu no dia 23, com recorde e Tributo; `reign-pause` mostra a Pausa com "Encerrar reinado"; `rematch` mostra o Planejamento do dia 16 com a prévia do Chefe que volta ferido; `crowded-rematch` e `crowded-notice` mostram as maiores prévias possíveis, a da revanche com todos os tipos de inimigo e a do aviso de Chefe com 5 Traços, para conferir que não cobrem a Mão; `tribute` mostra o Tributo na tela de Derrota; `sheet` mostra a Ficha de uma Forja, com a Área de influência destacada e as construções afetadas contornadas; `sheet-building` mostra a Ficha de um Quartel com várias Melhorias, Alojamento e Decretos, com os Lotes de origem contornados; `reveal` congela a Mão no meio da revelação, com uma Rara pulsando e a última carta virando; `legendary` mostra a Mão com a Legião dos Mártires recém-revelada como 4ª carta, soltando o feixe roxo, com um Cemitério no Tabuleiro e a Morte explosiva ativa; `legendary-board` mostra no Tabuleiro uma Arquearia transformada em Chuva eterna e um Quartel em Fortaleza de ferro, com o tom roxo e a fita com o nome, ao lado de uma Arquearia comum de nível 3; `fusion-hint` mostra a Morte explosiva com o brilho roxo do Ingrediente que falta para a Legião, ainda não descoberta, e o Farol com "Combina com Chuva eterna", já descoberta no Perfil em memória; `charge` mostra os dois exércitos formados frente a frente dos lados da Linha central, um instante antes do Grito; `shield` monta um Tabuleiro com Monastérios, Altares e Santuário, Égide e Retribuição ativas, e captura a Batalha logo depois do Grito, com o trecho claro do Escudo nas barras de vida; `exhaustion` adianta a Batalha até a Exaustão e captura o aviso na tela, com todos perdendo vida; `levels` abre o painel de uma Arquearia de nível 4, com construções de níveis altos no Tabuleiro; `reserve` mostra a Mão com uma Forja na Reserva, à esquerda, e a Torre da Mão selecionada, pronta para trocar de lugar com ela; `full-hand` mostra a maior Mão possível, com 6 cartas, ao lado dos dois espaços da Reserva; `empowered` mostra a prévia de uma Onda do Reinado no teto de 250, com a linha "Reforçados"; `horde` monta 500 tropas contra a força de 500 inimigos dentro do teto (250, com o dobro de vida e dano), com o FPS na tela e registra no log a média de FPS na luta depois do Grito; meça em release com `cargo run --release`; `traits` abre o Espólio depois da rodada 10 com as 3 opções de Facção, seus Traços e prêmios; `trait-choice` abre a escolha do Traço permanente depois do chefe; `permanent-traits` mostra 3 Traços permanentes no topo, com a regra de um aberta, e a prévia de uma Onda com 5; `reign-spoils` abre o Espólio do chefe com 3 permanentes; `elite-choice` abre a escolha de Decreto pós-elite, com 3 Decretos grátis já revelados).

Teclas de debug: F1–F4 criam inimigos sob o cursor (com Shift, tropas aliadas); F7–F11 constroem no Lote sob o cursor (Quartel, Arquearia, Lançaria, Monastério, Torre), e repetir a tecla sobe o nível.

## Assets

- Unidades: frames 192×192 (Lancer 320×320), olhando para a direita; usar `flip_x` para a esquerda.
- Terreno: tiles 64×64; o 9-slice de grama plana fica nas colunas/linhas 0..3 de `Tilemap_color*.png` (grade 9×6).
- Cor da água: `(71, 171, 169)`, usada como `ClearColor`.
