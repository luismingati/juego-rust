# 06: Batalha em escala: 500 contra 500

**What to build:** a Batalha roda a cerca de 60 fps em release com 500 unidades de cada lado e continua legível. A barra de vida só aparece em quem está ferido. Números de dano e efeitos de impacto ficam limitados a uns 30 ativos, com prioridade para críticos e golpes grandes. Uma demo `horde` monta 500 contra 500 e mostra o FPS na tela, para conferência manual.

**Blocked by:** 05 (Formação e Grito)

**Status:** done

- [x] Barra de vida criada só quando a unidade é ferida
- [x] Limite de ~30 números de dano e efeitos ativos, com prioridade para críticos e golpes grandes (função pura testada)
- [x] Demo `horde`: 500 contra 500, formação, Grito e luta, com FPS na tela; `CLAUDE.md` atualizado
- [x] Teste no `Sim`: uma Batalha de 500 contra 500 termina dentro de um tempo de jogo razoável (sem medir tempo real)
- [x] Ajustes de desempenho (perfilar a demo `horde` em release) até ficar perto de 60 fps; registrar o FPS medido nas notas do ticket

## Notas da implementação

- **FPS medido** (release, Apple M2, demo `horde` com 505 aliados contra 500 inimigos, média dos 16 s de luta depois do Grito):
  - em janela, sem vsync: 76 a 110 fps, variando com a carga da máquina (antes do `Msaa::Off`: 55 a 104 fps);
  - com `JUEGO_OFFSCREEN=1`: 290 a 410 fps. A simulação e o preparo dos sprites estão folgados; na janela, o limite é o preenchimento em retina;
  - pior quadro: de 18 a 42 ms.
- **Ajustes de desempenho**: a câmera passou a usar `Msaa::Off`, que é inútil em pixel art com amostragem *nearest* e custava uns 25% na janela. A grade espacial do 01 já tinha resolvido o custo da IA.
- **Barra de vida**: já era criada só quando a unidade estava ferida. A decisão virou a função pura `bar_change` em `units/combat.rs`, com teste.
- **Limite de efeitos** (`units/fx_budget.rs`):
  - `admit` é uma função pura com testes. Admite primeiro os candidatos de maior prioridade e, com o limite cheio, um golpe maior substitui o efeito vivo mais fraco.
  - Os limites são de 30 números de dano (`MAX_POPUPS`) e 30 efeitos de impacto (`MAX_IMPACTS`, que somam poeira de morte, impacto em área e brilho de cura).
  - A prioridade do número é o dano, que perde metade do peso ao longo da vida do popup. O impacto em área usa o dano do golpe, a poeira de morte usa um valor fixo alto e a cura, um valor baixo.
  - O jogo não tem golpe crítico. "Golpe grande" é o dano bruto; se o crítico surgir, ele entra como prioridade maior no `admit`.
- **Demo `horde`** (`src/debug/horde.rs`):
  - 500 tropas aliadas acampadas à esquerda e uma Onda de 500 inimigos (40% guerreiros, 20% lanceiros, 30% arqueiros e 10% monges), com Formação, Grito e luta.
  - Na tela aparecem o FPS e o número de unidades. A demo desliga o vsync e registra no log a média de FPS da luta antes da captura, aos 24 s.
  - Como o jogo passa de 60 fps, a captura agora fecha o jogo assim que a imagem é salva. A saída por quadro ficou só como reserva.
- **Teste no `Sim`**: `a_battle_of_500_against_500_ends_in_reasonable_game_time` exige que a Batalha acabe em até 120 s de jogo. Hoje ela acaba em cerca de 70 s.
- **Bug corrigido na IA do 04**: a espera na fila criava ciclos. Com centenas de arqueiros, A esperava por B e B esperava por A, e a Batalha travava com dezenas vivos dos dois lados. Agora só se espera por um aliado à frente que já alcança o inimigo (`blocks_the_way`, em `units/ai.rs`).
  - Isso mudou a dinâmica do teste de estresse de Decretos (`explosive_death_graveyard...`), que passou a disparar 45 explosões em vez das 50 exigidas. A Onda do teste subiu de 1000 para 1500 pontos, e a exigência continua a mesma.
- **Postos além da borda**: com 500 por lado, a Retaguarda inimiga fica presa à borda direita e a separação acomoda as unidades. Na captura, os exércitos se encontram na Linha central sem travar.
- **Fora do escopo**: câmera que enquadra o exército inteiro. A Onda de 500 passa da borda direita da tela no zoom inicial.
