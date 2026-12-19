# Juego

RTS 2D medieval feito em Rust com [Bevy](https://bevyengine.org/), usando o pacote gratuito
[Tiny Swords](https://pixelfrog-assets.itch.io/tiny-swords) da Pixel Frog.

## Rodando

Requer Rust 1.97.1+ (instale via [rustup](https://rustup.rs)).

```sh
cargo run              # build normal
cargo run --features dev   # build de desenvolvimento, com linking dinâmico (compila mais rápido)
```

## Assets

`assets/tiny_swords/` contém os PNGs do Tiny Swords (Free Pack), sem os arquivos `.aseprite`.
Unidades usam frames de 192×192 (Lancer: 320×320) e o terreno usa tiles de 64×64.
