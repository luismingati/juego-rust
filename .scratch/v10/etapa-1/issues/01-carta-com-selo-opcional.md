# 01: Carta com Selo opcional na Mão e na Reserva

**What to build:** a Mão e a Reserva passam a guardar uma carta com identificador e Selo opcional, e o preço passa a sair de uma única função pura que recebe carta, Selo e destino. Nada muda para o jogador: nenhuma carta sai com Selo ainda. É o prefactor de que os Selos dependem.

Expandir e contrair cabem neste ticket, sem lotes separados: um identificador puro se converte em carta sem Selo, então as demos e os testes que montam a Mão continuam compilando, e o compilador aponta os outros usos.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** cards, ui (Mão, revelação, escolha de jogada), rounds (Rara garantida), bot

**Status:** ready-for-agent

- [ ] Existe o tipo Selo, com os cinco valores, e a carta com Selo opcional. A carta sem Selo é o valor padrão
- [ ] Mão, Reserva, guardar, trocar de lugar e jogar da Reserva levam o Selo junto
- [ ] O aviso de carta jogada informa o Selo, inclusive nos caminhos próprios: descarte de Poder, Poder jogado da Reserva e Cópia régia
- [ ] Validação, jogada, descarte de Poder, Cópia régia, tela e bot usam a mesma função de preço; nenhum lugar lê o preço da tabela por conta própria
- [ ] A função de preço recebe também o destino, porque na etapa 1 o preço de uma carta com Selo muda conforme o Lote: ao subir o nível, só vale o preço do Selo se ele passar
- [ ] A Mão nova, a troca de Mão, a Lendária mantida e o prêmio de Rara garantida produzem cartas do tipo novo; a visão do bot também
- [ ] Cenário no `Sim`: uma carta com Selo guardada na Reserva atravessa a Batalha e volta à Mão com o mesmo Selo
- [ ] A mesma seed dá a mesma Mão e a mesma run do bot de antes
- [ ] A forma antiga não sobra em nenhum uso: contração feita no fim do ticket
