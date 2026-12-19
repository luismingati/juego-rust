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
| Selecionar unidade | Clique esquerdo |
| Selecionar várias | Arrastar com o botão esquerdo |
| Adicionar à seleção | Shift + clique/arraste |
| Mover selecionadas | Clique direito |
| Mover a câmera | WASD / setas, ou arrastar com o botão do meio |
| Zoom | Rodinha do mouse / pinça no trackpad |

## Desenvolvimento

```sh
cargo test                                          # testes unitários
JUEGO_SCREENSHOT=/tmp/shot.png cargo run            # salva uma captura e fecha
JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_DEMO=1 cargo run   # idem, com unidades selecionadas/andando
JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_ZOOM=2 cargo run   # idem, com zoom inicial
```

## Assets

`assets/tiny_swords/` contém os PNGs do Tiny Swords (Free Pack), sem os arquivos `.aseprite`.
Unidades usam frames de 192×192 (Lancer: 320×320) e o terreno usa tiles de 64×64.
