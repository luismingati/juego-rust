# 13: Efêmera

**What to build:** a carta Efêmera custa metade e some no Espólio da terceira Batalha, contando a do dia em que foi jogada. O jogador vê quantos dias faltam.

**Blocked by:** 03 (Demolir Melhorias e Lendárias), 09 (Selos em Decretos e Poderes)

**Bloqueio externo:** nenhum

**Área de código:** cards, board, rounds (Espólio e relatório), ui (painel, Decretos, Poderes)

**Status:** ready-for-agent

- [ ] Vale para construção, Melhoria, Decreto e Poder. Metade do preço, arredondada para cima; o prazo de 3 Batalhas é um número do `Balance`
- [ ] A saída é o último passo do Espólio, depois da Dourada e da cobrança, e passa pelo ponto único de Demolição, sem devolver ouro. Os níveis pagos vão junto
- [ ] A construção ou Melhoria que some conta como Demolição para as cartas que reagem; Decreto e Poder que somem, não
- [ ] No Decreto, some uma cópia, e o acumulado (Crônica de guerra, Banco real) só fica se restar outra. No Poder, o espaço fica livre
- [ ] O relatório da Batalha no Espólio continua mostrando a construção que sumiu. Hoje ele lê o Tabuleiro na hora de desenhar, e a linha se perderia
- [ ] A Efêmera nunca passa para uma construção que já estava no Lote: preço normal, só sobe o nível
- [ ] O Lote Efêmero transformado em Lendária perde o Selo e fica permanente; a escolha de Aprimoramento e afins não muda o prazo
- [ ] Demolida antes do prazo, devolve metade do que foi pago, com o preço já reduzido
- [ ] O Espelho copia o efeito e não o prazo: ele fica e se apaga quando a Melhoria some
- [ ] O painel, a Ficha, a lista de Decretos e o espaço do Poder mostram os dias que faltam
- [ ] Uma Lendária na Mão fica apagada se o Ingrediente dela some, também quando é um Decreto ou Poder
- [ ] Cenários no `Sim`: some no Espólio da terceira Batalha, nos quatro tipos; subir nível, Fusão, demolir antes e acumulado do Decreto com uma e duas cópias
- [ ] A Efêmera entra no sorteio e aparece no GDD
