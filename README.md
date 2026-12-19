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
| Usar um Poder | 1–4 e clique no alvo (Esc ou clique direito cancela) |
| Escolher carta | Clique ou 1–3 |
| Pausar | Esc |
| Mover a câmera | WASD / setas, ou arrastar com o botão do meio |
| Zoom | Rodinha do mouse / pinça no trackpad |
| Debug: tropa inimiga no cursor | F1 guerreiros, F2 lanceiros, F3 arqueiros, F4 monges |
| Debug: tropa aliada no cursor | Shift + F1–F4 |
| Debug: Poderes de teste | F6 (Shift + F6 para mais) |

## Desenvolvimento

```sh
cargo test                                          # testes unitários
JUEGO_SCREENSHOT=/tmp/shot.png cargo run            # salva uma captura e fecha
JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_DEMO=wave cargo run   # idem, com uma onda atacando o castelo
JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_ZOOM=2 cargo run   # idem, com zoom inicial
```

## Assets

`assets/tiny_swords/` contém os PNGs do Tiny Swords (Free Pack), sem os arquivos `.aseprite`.
Unidades usam frames de 192×192 (Lancer: 320×320) e o terreno usa tiles de 64×64.
