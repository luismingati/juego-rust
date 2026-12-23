# 06: Casa dos selos

**What to build:** no Reinado, quem tem a Segunda Reserva pode pagar para pôr um Selo Dourada, Gêmea ou Fincada, à escolha, numa carta da Reserva.

**Blocked by:** 03 (Ameias e as Obras que abrem no Reinado)

**Bloqueio externo:** etapa 1, 08 (Selo na carta, no Lote e na Ficha); etapa 1, 10 (Gêmea em construções e Melhorias); etapa 1, 14 (Fincada)

**Encaixe:** etapa 1: a carta da Reserva guarda um Selo; existem os efeitos de Dourada, Gêmea e Fincada, a função que diz quais Selos cabem em cada carta, o preço pelo Selo e o desenho do Selo na carta

**Área de código:** buildings, cards (Reserva), ui

**Status:** done

- [x] Casa dos selos abre com a Segunda Reserva, custa 500, ×1,4 a cada compra, sem limite
- [x] O botão abre a escolha da carta da Reserva e do Selo; só aparecem os Selos que cabem na carta, menos o que ela já tem
- [x] O ouro só é cobrado ao confirmar; cancelar não cobra nem muda o preço da próxima compra
- [x] O Selo novo substitui o antigo, e o preço da carta na Reserva muda na hora
- [x] Sem carta que aceite Selo, com a Reserva vazia ou só com uma Lendária, o botão fica apagado com o motivo
- [x] Cenários no `Sim`: a troca de um Selo por outro, com o preço novo da carta; jogar a carta dá o efeito do Selo novo; confirmação de um Selo que não cabe é recusada sem cobrar
- [x] Teste puro das opções por carta
- [x] As demos `works` e `reign-works` mostram Casa dos selos ao lado da Segunda Reserva; a escolha da carta e do Selo é conferida numa captura
- [x] O sorteio atual do bot, que compra Obras sem escolher alvo, ignora esta Obra até o ticket 16
- [x] GDD: a linha e as regras de Casa dos selos em "Obras do Castelo" (vai no fechamento da etapa, num commit só de documentos)

## Notas

- Confirmar é um clique só: cada opção já é o par carta e Selo, com a regra do Selo e o preço novo da carta. Cancelar, Esc ou clique direito não cobram.
- A Segunda Reserva é a única Obra que abre esta; o dobro do Mestre de obras vale também aqui.
- A demo nova `seal-house` mostra a escolha.
