# 15: O bot mede as cartas de Facção

**What to build:** o relatório do bot mostra, para cada carta de Facção, quantas vezes ela foi oferecida e comprada e a vitória das runs que a compraram.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão)

**Bloqueio externo:** nenhum

**Área de código:** bot

**Status:** ready-for-agent

- [ ] Uma seção própria por política, na ordem dos conjuntos: ofertas, compras, taxa de compra e taxa de vitória de quem comprou. As cartas novas entram sozinhas pelo catálogo
- [ ] A oferta conta uma vez por entrega. A carta guardada na Reserva e jogada depois conta uma compra só
- [ ] Mostra também quantas Ondas de cada Facção foram vencidas e quantas trouxeram carta, para conferir a chance por número de Traços
- [ ] O bot joga as cartas como qualquer outra, e a Facção continua sorteada. Uma run inteira nunca trava com uma carta de Facção na Mão, na Reserva ou nos Poderes
- [ ] A mesma seed com a mesma política dá sempre a mesma run
- [ ] Testes do relatório com runs de exemplo e com nenhuma run; um teste joga runs com seed fixa e encontra ao menos uma entrega
- [ ] GDD (parte "Bot") e `CLAUDE.md` descrevem a seção nova
