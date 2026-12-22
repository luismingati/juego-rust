# 04: Cantos fixos do Lote

**What to build:** cada informação do Tabuleiro ganha um lugar fixo no Lote, descrito num ponto só do código. O nível e a fita da Lendária passam a usá-lo, e os lugares do Selo, do Terreno, da Planta e das marcas ficam prontos para quem vier depois.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** board (sprites do Tabuleiro e das Melhorias)

**Status:** done

- [x] Uma função pura dá a posição e o tamanho de cada lugar: Selo em cima à esquerda, Terreno em cima à direita, Planta embaixo à esquerda, marcas à direita acima da fita, e nível ou nome da Lendária embaixo no centro
- [x] Teste: os lugares não se sobrepõem e cabem no Lote, em construção e em Melhoria. A fita com nome comprido da Lendária continua mais larga que o Lote, como hoje, sem cobrir o que está nos outros lugares
- [x] O ícone da Melhoria copiada no Espelho continua visível e não ocupa nenhum lugar reservado
- [x] Quem desenha num lugar diz se some na Batalha. Selo, Planta e marcas somem; construção, nível e Terreno ficam. Um teste cobre a ida à Batalha e a volta
- [x] Nada aparece na tela para o que ainda não existe
- [x] A demo `board-marks` mostra um Tabuleiro 5×5 cheio, com níveis, Lendárias e Espelhos, e está na lista do `CLAUDE.md`. Os tickets que trazem Selos e marcas acrescentam a sua parte
- [x] Capturas de `board-marks`, `legendary-board` e `mirror` conferidas
- [x] A tabela de cantos vai para a seção de Interface do GDD; Terreno, Planta e Vidente continuam na seção 12

## Notas

- O lugar da Planta fica logo acima da fita do nível, para nenhum dos dois se cobrir.
- O GDD e o CLAUDE.md entram no lote de documentação do fim da etapa.
