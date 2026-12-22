# 01: Carta com Selo opcional na Mão e na Reserva

**What to build:** a Mão e a Reserva passam a guardar uma carta com identificador e Selo opcional, e o preço passa a sair de uma única função pura que recebe carta, Selo e destino. Nada muda para o jogador: nenhuma carta sai com Selo ainda. É o prefactor de que os Selos dependem.

Expandir e contrair cabem neste ticket, sem lotes separados: um identificador puro se converte em carta sem Selo, então as demos e os testes que montam a Mão continuam compilando, e o compilador aponta os outros usos.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** cards, ui (Mão, revelação, escolha de jogada), rounds (Rara garantida), bot

**Status:** done

- [x] Existe o tipo Selo, com os cinco valores, e a carta com Selo opcional. A carta sem Selo é o valor padrão
- [x] Mão, Reserva, guardar, trocar de lugar e jogar da Reserva levam o Selo junto
- [x] O aviso de carta jogada informa o Selo, inclusive nos caminhos próprios: descarte de Poder, Poder jogado da Reserva e Cópia régia
- [x] Validação, jogada, descarte de Poder, Cópia régia, tela e bot usam a mesma função de preço; nenhum lugar lê o preço da tabela por conta própria
- [x] A função de preço recebe também o destino, porque na etapa 1 o preço de uma carta com Selo muda conforme o Lote: ao subir o nível, só vale o preço do Selo se ele passar
- [x] A Mão nova, a troca de Mão, a Lendária mantida e o prêmio de Rara garantida produzem cartas do tipo novo; a visão do bot também
- [x] Cenário no `Sim`: uma carta com Selo guardada na Reserva atravessa a Batalha e volta à Mão com o mesmo Selo
- [x] A mesma seed dá a mesma Mão e a mesma run do bot de antes
- [x] A forma antiga não sobra em nenhum uso: contração feita no fim do ticket

## Notas

- O destino é o tipo `Landing`: `Fresh` (Lote vazio, espaço novo) ou `Over(Selo de quem já está lá)`. O Selo que cada construção e Poder guardam entra nos tickets 07 e 09.
- As frações de preço dos cinco Selos já estão no `Balance`; nenhuma carta sai com Selo ainda.
