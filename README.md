# Juego

Jogo 2D medieval de construção de reino com cartas e batalhas automáticas, feito em Rust com [Bevy](https://bevyengine.org/), usando o pacote gratuito
[Tiny Swords](https://pixelfrog-assets.itch.io/tiny-swords) da Pixel Frog.

## Rodando

Requer Rust 1.97.1+ (instale via [rustup](https://rustup.rs)).

```sh
cargo run              # build normal
cargo run --features dev   # build de desenvolvimento, com linking dinâmico (compila mais rápido)
```

## Controles

| Ação | Comando |
|------|---------|
| Jogar uma carta | Clique na carta; construções e Melhorias pedem um clique no Lote |
| Subir o nível de uma construção | Jogue a mesma carta de construção em cima dela (os Lotes válidos ficam em azul) |
| Mover uma construção | Arraste-a para outro Lote, ou clique nela e depois no destino (custa ouro) |
| Trocar a Mão | Botão "Trocar Mão" (preço crescente) |
| Começar a Batalha | Botão "Batalhar" ou Espaço (bloqueado enquanto houver Especialização pendente) |
| Velocidade da Batalha | Tab ou Espaço alterna 1×/2×/4× |
| Usar um Poder | 1–4 e clique no alvo |
| Sair do Espólio | Escolha a facção da próxima rodada ou Espaço |
| Cancelar seleção | Clique direito ou Esc |
| Pausar | Esc ou a engrenagem |
| Mover a câmera | WASD / setas, ou arrastar com o botão do meio |
| Zoom | Rodinha do mouse / pinça no trackpad |
| Debug: tropa inimiga no cursor | F1 guerreiros, F2 lanceiros, F3 arqueiros, F4 monges |
| Debug: tropa aliada no cursor | Shift + F1–F4 |
| Debug: Poderes de teste | F6 (Shift + F6 para mais) |
| Debug: construir no Lote sob o cursor | F7 Quartel, F8 Arquearia, F9 Lançaria, F10 Monastério, F11 Torre |

## Desenvolvimento

```sh
cargo test                                          # testes unitários
JUEGO_SCREENSHOT=/tmp/shot.png cargo run            # salva uma captura e fecha
JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_DEMO=battle cargo run   # idem, no meio de uma Batalha
JUEGO_OFFSCREEN=1 JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_DEMO=victory cargo run   # renderiza fora da janela
JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_ZOOM=2 cargo run   # idem, com zoom inicial
```

## Assets

`assets/tiny_swords/` contém os PNGs do Tiny Swords (Free Pack), sem os arquivos `.aseprite`.
Unidades usam frames de 192×192 (Lancer: 320×320) e o terreno usa tiles de 64×64.
