# 13: Cartas de Facção com Selo e com Demolição

**What to build:** as cartas de Facção passam a poder vir com Selo e a reagir direito à Demolição, como todas as outras.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão); 05 (Milícia e Clareira); 06 (Décimo golpe); 07 (Mesma lâmina); 08 (Vira-casaca e os convertidos); 09 (Celeiro); 10 (Moenda); 11 (Vendaval); 12 (Segundo amanhecer)

**Bloqueio externo:** etapa 1, 03 (Demolir Melhorias e Lendárias); etapa 1, 10 (Gêmea em construções e Melhorias); etapa 1, 11 (Gêmea em Decretos, Poderes, Dádivas e expansão); etapa 1, 13 (Efêmera)

**Encaixe:** etapa 1: carta com Selo na Mão, na Reserva, no Tabuleiro, nos Decretos e nos Poderes; o efeito da Gêmea em cada tipo de carta; e a Demolição pelo painel do Lote

**Área de código:** cards, board, rounds

**Status:** done

- [x] A carta de Facção entregue tem a mesma chance de Selo das outras, sorteado entre os que cabem nela, e o mantém na Reserva
- [x] Decretos de Facção com Gêmea contam como duas cópias. A Mesma lâmina nunca vem Gêmea. A Efêmera que sai do Decreto tira o efeito da cópia
- [x] Celeiro e Moenda Gêmeos dobram o bônus que dão, não o que acumulam. O Espelho copia o bônus em dobro
- [x] Segundo amanhecer Gêmeo atrasa dois dias, e a prévia mostra os dias certos. Vendaval Gêmeo tem 2 usos
- [x] Demolir o Celeiro ou a Moenda perde o acumulado, e a carta nova no mesmo Lote começa do zero. O mesmo vale quando a Efêmera acaba
- [x] Demolir um vizinho aumenta na hora o bônus da Clareira
- [x] A Milícia lê o nível com que a construção Fincada entrou, então não vale para ela
- [x] Cenários no `Sim` para cada item, inclusive o dia seguinte e o Chefe com o Segundo amanhecer Gêmeo jogado no dia 9
- [x] GDD e Fichas atualizados onde o Selo muda o texto da carta

## Notas

- A Gêmea nunca cabe na Mesma lâmina porque o sorteio de Selo lê `Decree::stacks`, a mesma regra que a tira da Cópia régia.
- O Pátio junto com a Gêmea multiplica (testado na Moenda).
- GDD e textos das Fichas vão no lote de documentos do fim da etapa.
