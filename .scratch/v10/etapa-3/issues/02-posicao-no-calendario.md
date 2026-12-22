# 02: A posição no calendário separada da rodada

**What to build:** prefactor, sem mudar o jogo: a run passa a saber duas coisas, a rodada de verdade e a posição dela no calendário dos inimigos. Hoje são o mesmo número e muitos sistemas leem a rodada direto. É a base do Segundo amanhecer.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Encaixe:** As Audiências (etapa 4) e o Embargo (etapa 5) também vão ler a posição.

**Área de código:** rounds, cards, ui, debug, bot

**Status:** done

- [x] A run guarda o atraso do calendário. A posição de um dia já começado não muda: o atraso só vale a partir do dia seguinte. Sem atraso, a posição é igual à rodada
- [x] Leem a posição: tipo de Onda, orçamento, tipos de inimigo disponíveis, vida e dano dos inimigos (inclusive os Reforços do Profeta), quantidade de Traços das opções, Facção fixa, respiros, elites, anúncio e dia do Chefe
- [x] Leem a rodada de verdade: teto de Juros, ouro do prêmio do Espólio, recorde, Tributo, relatório do bot e o "Dia" na tela
- [x] A opção escolhida no Espólio continua sendo reconhecida pela rodada de verdade, e o prêmio dela usa a rodada de verdade, mesmo com a Onda na posição atrasada
- [x] A queda do Chefe é registrada de um jeito que serve aos dois usos: o prêmio do dia em que ele caiu (rodada) e a conta do próximo Chefe (posição). Respiro depois da queda, revanche e Vitória continuam certos
- [x] A decisão de Decreto depois da elite usa a posição do dia da Batalha
- [x] Função pura do calendário testada com atraso 0, 1 e 2: elites, respiros, anúncio e Chefe no primeiro ato e no Reinado, com o próximo Chefe nos dias 21, 26 e 31 com atraso 1
- [x] Um cenário no `Sim` que liga o atraso direto no estado da run mostra o dia seguinte com a mesma força de Onda e os Juros da rodada de verdade
- [x] Os testes atuais do calendário, da elite, do Chefe e do Reinado passam sem mudar o esperado, e uma run do bot com a mesma seed termina igual a antes

## Notas

- O estado da run guarda o atraso já valendo e os dias ainda por atrasar. Um atraso de dois dias repete a posição de hoje por dois dias, em vez de voltar a uma posição anterior.
- Conferido depois: 6 runs por política, seeds 1 a 6, terminam iguais com e sem este ticket (1439b3b e bcc846a).
