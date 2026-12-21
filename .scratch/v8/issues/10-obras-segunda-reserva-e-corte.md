# 10: Obras: Segunda Reserva e Corte ampliada

**What to build:** as duas Obras que ajudam a montar a build. A Segunda Reserva abre outro lugar para guardar carta, e a Corte ampliada traz 1 carta a mais em cada Mão.

**Blocked by:** 09 (Obras: Muralhas e Torreão)

**Status:** done

- [x] Segunda Reserva custa 150, e Corte ampliada, 250; compradas, aparecem como concluídas e não podem ser compradas de novo
- [x] Com a Segunda Reserva, 2 cartas ficam guardadas entre rodadas; o jogador escolhe em qual espaço guardar, e guardar num espaço cheio troca as duas cartas
- [x] Uma Lendária em qualquer um dos dois espaços não é oferecida de novo
- [x] A Corte ampliada vale a partir da próxima distribuição ou troca de Mão e soma com o Cálice
- [x] A Mão máxima (Corte, Cálice e Lendária) cabe na tela junto dos dois espaços de Reserva, conferido por captura
- [x] Zeradas na run nova; GDD atualizado

## Notas da implementação

- `Reserve` guarda uma lista de espaços: `card(espaço)`, `spaces()`, `holds(carta)` e `open_space()`. `CardSource::Reserve(espaço)`, `StashCard`, `PlayReserved` e `ReplacePowerWithReserved` levam o espaço.
- A Corte ampliada soma em `Works::court_cards` na hora de sortear; a Mão já na tela não muda.
- `WorkTerms::once(preço)` cria uma Obra de compra única. O painel não mostra "Compradas" nessas Obras.
- A fileira de cartas encolhe inteira quando não cabe na largura da tela. Em 1280×720, a Mão máxima (6 cartas e 2 espaços) fica em cerca de 74%; com até 3 cartas e 2 espaços nada encolhe. Demo `full-hand`.
- O bot já joga com os dois espaços: guarda no vazio e, cheios, troca a carta mais barata. Comprar Obras fica para o ticket do bot.
- Painel das Obras (09), conferido no jogo rodando com entradas simuladas: Esc fecha sem abrir a Pausa, clique direito e clique fora também fecham, e um segundo Esc abre a Pausa.
