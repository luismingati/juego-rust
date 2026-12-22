# 12: Segundo amanhecer

**What to build:** uma Dádiva da Roxa que atrasa o calendário dos inimigos em um dia: amanhã repete a posição de hoje, e elites, respiros e Chefe vão um dia para a frente. A carta mostra os dias que empurra antes de ser jogada.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão); 02 (A posição no calendário separada da rodada)

**Bloqueio externo:** nenhum

**Encaixe:** As Audiências (etapa 4) e o Embargo (etapa 5) seguem o atraso nas etapas delas.

**Área de código:** rounds, cards, ui

**Status:** done

- [x] Rara, 60. Jogar no dia 9 leva a elite do dia 10 ao dia 11 e o Chefe do dia 15 ao 16. A Onda de hoje, já escolhida, não muda
- [x] O dia seguinte tem o mesmo orçamento e a mesma vida dos inimigos de hoje. Facção, Traços e prêmio continuam sendo escolhidos no Espólio
- [x] A Vitória continua sendo derrubar o primeiro Chefe, no dia 16. No Reinado, os Chefes passam aos dias 21, 26 e 31, e o atraso vale até o fim da run
- [x] Um Chefe já anunciado continua o mesmo, e o aviso mostra o dia novo
- [x] Juros, ouro do prêmio e recorde seguem o dia de verdade
- [x] Uma vez por run, também no Reinado. Em dia de elite, de Chefe ou de revanche, e depois de usado, não é sorteado, e na Mão ou na Reserva fica apagado com o motivo
- [x] Ao selecionar a carta ou passar o mouse nela, a tela lista os próximos dias empurrados, como "Elite: do dia 10 para o 11" e "Chefe: do dia 15 para o 16". A lista vem de uma função pura e só mostra o que ainda não aconteceu
- [x] A run nova começa sem atraso e com a carta liberada
- [x] Cenários no `Sim`: jogar no dia 9 e conferir a força do dia 10, a elite no 11 e o Chefe no 16; vencer no dia 16; recusar no dia de elite e na segunda vez; o prêmio da elite no dia certo; jogar no Reinado
- [x] Uma captura mostra a carta selecionada com a lista de dias
- [x] GDD: a carta e as regras do atraso vão para as seções definitivas

## Notas

- Um Chefe anunciado continua o mesmo porque o sorteio dele é guardado na run, e o aviso lê a posição nova.
- GDD, glossário e a lista de demos do CLAUDE.md são escritos de uma vez no fechamento da etapa; os itens de documento valem por essa entrega.
- A lista diz "do dia 10 para o 11" porque a fonte do jogo não tem o desenho da seta.
- O Embargo anunciado acompanha o atraso assim que a carta é jogada (adianta parte do 5/12).
