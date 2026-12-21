# 12: Gulosa "tropas primeiro" e rebalanceamento

**What to build:** o ticket 11 mostrou que a política gulosa não serve de jogador médio: ela compra a carta mais cara que cabe, que quase sempre é um Decreto, e perde com o Quartel inicial e meia dúzia de Decretos. Este ticket muda a política e refaz o balanceamento a partir dela.

- A gulosa passa a preferir construção de tropa (Quartel, Arquearia, Lançaria, Monastério) a qualquer outra carta. Dentro de cada grupo, continua valendo "a mais cara que cabe no ouro". O posicionamento, a Reserva, os Poderes no Grito e as escolhas ao acaso não mudam.
- A poupadora herda a mesma preferência, mantendo a regra de só gastar o que passa do ouro do teto de Juros.
- A aleatória não muda.
- Com a política nova, ajustar os números do `Balance` até as metas do ticket 11, no Brasão 0:
  - a gulosa vence entre 40% e 60% das runs;
  - a aleatória vence menos de 5%;
  - as derrotas ficam entre as rodadas 6 e 15, e nenhuma rodada concentra mais de um terço delas;
  - nenhuma carta tem taxa de escolha da gulosa abaixo de um quinto da média;
  - nos Brasões I a V, a vitória da gulosa cai a cada Brasão, sem chegar a zero no V.

O que pode ser mexido nos números é o mesmo do ticket 11. Regras do jogo não mudam. Se uma meta não fechar, o ticket registra até onde chegou e por quê.

**Blocked by:** 11 (Balanceamento com o bot)

**Status:** ready-for-agent

- [ ] Gulosa e poupadora preferem construção de tropa, com testes puros da política
- [ ] Relatório de mil runs por política com a política nova e os números atuais, salvo em `.scratch/v7/`
- [ ] Ajustes no `Balance` até as metas, com o relatório final salvo em `.scratch/v7/`
- [ ] Conferência nos Brasões I a V
- [ ] Testes que fixam números alterados atualizados, e GDD onde cita números mudados
- [ ] Ticket 11 fechado com referência a este; notas com o que mudou, por quê e as metas que não fecharam (se houver)
