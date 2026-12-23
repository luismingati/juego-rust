# 15: Chegada de cada Fusão no relatório do bot

**What to build:** o relatório do bot ganha uma tabela de Fusões: em quantas runs cada Lendária chegou à Mão, em quantas foi jogada e a taxa de vitória de quem jogou. Pode ser feito já, com as 12 Fusões de hoje.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** bot

**Status:** done

- [x] Cada política mostra, por Fusão do catálogo, runs em que chegou, runs em que foi jogada e vitória das que jogaram; a mesma run conta uma vez só por Fusão
- [x] Uma Fusão que nunca chegou aparece com zero, e uma Fusão nova entra na tabela sem mudar o relatório
- [x] Um teste confere que as compras do relatório também seguem a lista de Obras, para as quatro novas aparecerem sozinhas
- [x] Testes com runs de exemplo; a mesma seed com a mesma política continua dando a mesma run
- [x] `CLAUDE.md`: a descrição do relatório cita a tabela de Fusões (a frase está nas Notas; o `CLAUDE.md` é juntado no fim da v10)

## Notas

- A frase da tabela de Fusões para o `CLAUDE.md`: "por Fusão, runs em que a Lendária chegou à Mão, runs em que foi jogada e vitória das que jogaram".
