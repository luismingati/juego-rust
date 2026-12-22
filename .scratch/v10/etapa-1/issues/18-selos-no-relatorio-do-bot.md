# 18: Selos no relatório do bot

**What to build:** o bot joga cartas com Selo como qualquer outra, ordenando pelo preço ajustado, e o relatório mostra a taxa de escolha e de vitória por Selo.

**Blocked by:** 07 (Dourada na construção e na Melhoria)

**Bloqueio externo:** nenhum

**Área de código:** bot

**Status:** ready-for-agent

- [ ] As políticas usam o preço com Selo no Lote de destino, tanto para saber se cabe no ouro quanto para ordenar as cartas e escolher o que vai para a Reserva
- [ ] O registro da run guarda o Selo das cartas oferecidas e jogadas
- [ ] O relatório mostra, por política e por Selo, quantas cartas foram oferecidas, a taxa de escolha e a taxa de vitória das runs que jogaram ao menos uma. Os cinco têm linha, mesmo sem ocorrência
- [ ] O bot nunca demole
- [ ] Uma carta cujo preço normal não cabe no ouro, mas o do Selo sim, é jogada onde o Selo vale
- [ ] A mesma seed com a mesma política continua dando a mesma run
- [ ] Testes do relatório com runs montadas e uma run inteira do bot com Selos frequentes
- [ ] A descrição do relatório no `CLAUDE.md` cita a tabela de Selos
