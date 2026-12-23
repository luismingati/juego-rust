# 09: Celeiro

**What to build:** uma Melhoria da Amarela que faz o Esquadrão do Lote de cima crescer a run inteira: a cada 3 Ondas eliminadas, +1 tropa para sempre.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão)

**Bloqueio externo:** nenhum

**Encaixe:** A Demolição fica no ticket 13 e o Pátio, no 14.

**Área de código:** board, cards, ui, bot

**Status:** done

- [x] Rara, 60. A Área de influência ganha o formato Acima: só o Lote de cima. Na linha do topo não afeta nada, até o Tabuleiro crescer. Função pura testada nas bordas
- [x] Conta as Ondas eliminadas sem Vazamento enquanto está no Tabuleiro, como a Crônica de guerra. O acumulado e o que falta para a próxima tropa ficam na carta. O acumulado da Melhoria, hoje só de abates da Arena, passa a servir a qualquer Melhoria que cresce, se a Moenda ainda não tiver feito isso
- [x] O bônus vale na hora para qualquer construção de tropa posta em cima, acompanha o Celeiro ao trocar de Lote e não tem teto de valor. Uma construção que não gera tropa não ganha nada
- [x] As tropas a mais somam junto do Alojamento, antes de a Cidadela dobrar, e respeitam o teto de tropas vivas
- [x] O Espelho dá o mesmo número ao Lote de cima dele. Dois Celeiros contam separado
- [x] Só é sorteado com uma construção de tropa e um Lote livre
- [x] A Ficha do Celeiro mostra as tropas já acumuladas e quantas Ondas faltam. A Ficha da construção de cima mostra a origem. O formato aparece destacado ao posicionar, ao mover e na Ficha
- [x] O bot posiciona o Celeiro pelo alcance, como as outras Melhorias
- [x] Cenários no `Sim`: 3 Ondas eliminadas dão 1 tropa; uma com Vazamento não conta; mover mantém o valor; a Cidadela dobra o total; o Espelho repete
- [x] GDD: a carta e o formato Acima vão para as seções definitivas. Glossário: Acima entra em "Área de influência"

## Notas

- `PlacedUpgrade.kills` virou `growth`: o mesmo contador serve à Arena (abates), à Moenda (tropas) e ao Celeiro (Ondas).
- GDD, glossário e a lista de demos do CLAUDE.md são escritos de uma vez no fechamento da etapa; os itens de documento valem por essa entrega.
