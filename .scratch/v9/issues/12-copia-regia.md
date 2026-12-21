# 12: Cópia régia

**What to build:** a Dádiva Cópia régia dá uma cópia de um Decreto ativo, à escolha do jogador.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Jogar a Cópia régia abre a tela de escolha com os Decretos ativos, um de cada, sem repetir cópias
- [x] Escolher soma uma cópia do Decreto, que vale na hora, como um Decreto jogado da Mão
- [x] O ouro só é gasto quando a escolha é feita; fechar a tela cancela e a carta volta à Mão
- [x] A Cópia régia é Rara e só é sorteada com pelo menos um Decreto ativo
- [x] A carta guardada na Reserva sem Decreto ativo fica apagada, como as outras sem jogada válida
- [x] Cenários no `Sim`: a cópia soma o efeito do Decreto; sem Decreto, a carta não aparece na Mão
- [x] GDD atualizado com a Cópia régia no catálogo

## Notas da implementação

- A escolha abre a mesma tela do descarte de Poder, que virou `src/ui/play_choice_view.rs`: ela já tinha o "Cancelar", o Esc e o "nada é pago se cancelar" que o ticket pede. O painel cresce com a quantidade de opções (até 6 por linha).
- Cada Decreto aparece uma vez, com quantas cópias já valem.
- A regra fica em `src/cards/royal_copy.rs`: uma mensagem `CopyDecree` com a origem da carta (Mão ou Reserva) e o Decreto. Jogar a carta sem escolher é recusado e não gasta nada.
- Preço de primeira estimativa: 60 de ouro, igual ao das outras Raras do ADR 0002 que já entraram.
- O bot joga a carta: cada Decreto ativo é uma jogada possível. A aleatória sorteia entre elas; a gulosa e a poupadora ficam com a primeira. Sem isso a carta ficaria morta na Mão do bot.
- O teste `a_strike_lands_for_the_life_it_takes` supunha que o guerreiro batia antes do inimigo; a ordem dos sistemas mudou com a mensagem nova, e o teste passou a olhar só os golpes do guerreiro.
- Demo nova `royal-copy`, com todos os Decretos ativos; captura conferida (`JUEGO_OFFSCREEN=1`).
- `cargo clippy --all-targets` sem avisos e 1313 testes passando.
