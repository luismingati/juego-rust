# 13: Efêmera

**What to build:** a carta Efêmera custa metade e some no Espólio da terceira Batalha, contando a do dia em que foi jogada. O jogador vê quantos dias faltam.

**Blocked by:** 03 (Demolir Melhorias e Lendárias), 09 (Selos em Decretos e Poderes)

**Bloqueio externo:** nenhum

**Área de código:** cards, board, rounds (Espólio e relatório), ui (painel, Decretos, Poderes)

**Status:** done

- [x] Vale para construção, Melhoria, Decreto e Poder. Metade do preço, arredondada para cima; o prazo de 3 Batalhas é um número do `Balance`
- [x] A saída é o último passo do Espólio, depois da Dourada e da cobrança, e passa pelo ponto único de Demolição, sem devolver ouro. Os níveis pagos vão junto
- [x] A construção ou Melhoria que some conta como Demolição para as cartas que reagem; Decreto e Poder que somem, não
- [x] No Decreto, some uma cópia, e o acumulado (Crônica de guerra, Banco real) só fica se restar outra. No Poder, o espaço fica livre
- [x] O relatório da Batalha no Espólio continua mostrando a construção que sumiu. Hoje ele lê o Tabuleiro na hora de desenhar, e a linha se perderia
- [x] A Efêmera nunca passa para uma construção que já estava no Lote: preço normal, só sobe o nível
- [x] O Lote Efêmero transformado em Lendária perde o Selo e fica permanente; a escolha de Aprimoramento e afins não muda o prazo
- [x] Demolida antes do prazo, devolve metade do que foi pago, com o preço já reduzido
- [x] O Espelho copia o efeito e não o prazo: ele fica e se apaga quando a Melhoria some
- [x] O painel, a Ficha, a lista de Decretos e o espaço do Poder mostram os dias que faltam
- [x] Uma Lendária na Mão fica apagada se o Ingrediente dela some, também quando é um Decreto ou Poder
- [x] Cenários no `Sim`: some no Espólio da terceira Batalha, nos quatro tipos; subir nível, Fusão, demolir antes e acumulado do Decreto com uma e duas cópias
- [x] A Efêmera entra no sorteio e aparece no GDD

## Notas

- O prazo conta as Batalhas do conteúdo do Lote. A Efêmera nunca passa para construção que já lutou ou já estava lá.
- O GDD, o GLOSSARY e a frase da demo no CLAUDE.md entram no lote de documentação do fim da etapa.
