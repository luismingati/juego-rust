# 15: O bot mede as cartas de Facção

**What to build:** o relatório do bot mostra, para cada carta de Facção, quantas vezes ela foi oferecida e comprada e a vitória das runs que a compraram.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão)

**Bloqueio externo:** nenhum

**Área de código:** bot

**Status:** done

- [x] Uma seção própria por política, na ordem dos conjuntos: ofertas, compras, taxa de compra e taxa de vitória de quem comprou. As cartas novas entram sozinhas pelo catálogo
- [x] A oferta conta uma vez por entrega. A carta guardada na Reserva e jogada depois conta uma compra só
- [x] Mostra também quantas Ondas de cada Facção foram vencidas e quantas trouxeram carta, para conferir a chance por número de Traços
- [x] O bot joga as cartas como qualquer outra, e a Facção continua sorteada. Uma run inteira nunca trava com uma carta de Facção na Mão, na Reserva ou nos Poderes
- [x] A mesma seed com a mesma política dá sempre a mesma run
- [x] Testes do relatório com runs de exemplo e com nenhuma run; um teste joga runs com seed fixa e encontra ao menos uma entrega
- [x] GDD (parte "Bot") e `CLAUDE.md` descrevem a seção nova

## Notas

- GDD, glossário e a lista de demos do CLAUDE.md são escritos de uma vez no fechamento da etapa; os itens de documento valem por essa entrega.
