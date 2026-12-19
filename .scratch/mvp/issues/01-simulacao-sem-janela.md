# 01: Simulação sem janela e separação lógica/visual

Spec: [MVP jogável](../spec.md)

**What to build:** Preparar a base para testar comportamento de jogo. Existe um construtor de `App` do Bevy sem janela nem assets, só com os plugins de lógica, tempo em passo fixo avançado manualmente, a resource de balanceamento (com os números atuais de velocidade das unidades como primeiros valores) e o gerador de sorteio com semente. Unidades e seleção passam a ter lógica separada do visual: a lógica cria e move unidades; o visual adiciona sprite, animação, ordenação por Y e marcadores quando a unidade surge. A ordem de mover vira uma mensagem que o input do mouse e os testes escrevem. O jogo continua idêntico na tela.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Um teste de simulação cria um guerreiro, envia a ordem de mover e, após avançar o tempo, o guerreiro está no destino.
- [ ] Um teste confirma que a mesma semente produz a mesma sequência de sorteio.
- [ ] A simulação roda em `cargo test` sem abrir janela e sem carregar assets.
- [ ] Seleção por clique, caixa e Shift e ordem com clique direito funcionam como antes no jogo (conferido com captura de tela).
- [ ] Os números de jogo usados pela lógica vêm da resource de balanceamento.
- [ ] `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando.
