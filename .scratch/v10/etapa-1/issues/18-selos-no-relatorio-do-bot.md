# 18: Selos no relatório do bot

**What to build:** o bot joga cartas com Selo como qualquer outra, ordenando pelo preço ajustado, e o relatório mostra a taxa de escolha e de vitória por Selo.

**Blocked by:** 07 (Dourada na construção e na Melhoria)

**Bloqueio externo:** nenhum

**Área de código:** bot

**Status:** done

- [x] As políticas usam o preço com Selo no Lote de destino, tanto para saber se cabe no ouro quanto para ordenar as cartas e escolher o que vai para a Reserva
- [x] O registro da run guarda o Selo das cartas oferecidas e jogadas
- [x] O relatório mostra, por política e por Selo, quantas cartas foram oferecidas, a taxa de escolha e a taxa de vitória das runs que jogaram ao menos uma. Os cinco têm linha, mesmo sem ocorrência
- [x] O bot nunca demole
- [x] Uma carta cujo preço normal não cabe no ouro, mas o do Selo sim, é jogada onde o Selo vale
- [x] A mesma seed com a mesma política continua dando a mesma run
- [x] Testes do relatório com runs montadas e uma run inteira do bot com Selos frequentes
- [x] A descrição do relatório no `CLAUDE.md` cita a tabela de Selos

## Notas

- A ordem das cartas usa o preço no Lote em que a política jogaria; a Reserva usa o preço num Lote vazio.
- O GDD, o GLOSSARY e a frase da demo no CLAUDE.md entram no lote de documentação do fim da etapa.
