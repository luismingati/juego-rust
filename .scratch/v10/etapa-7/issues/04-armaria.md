# 04: Armaria

**What to build:** no Reinado, quem tem o Torreão pode comprar Armaria sem limite, e cada compra multiplica por 1,1 o dano das tropas, das Torres e do próprio Torreão.

**Blocked by:** 03 (Ameias e as Obras que abrem no Reinado)

**Bloqueio externo:** nenhum

**Área de código:** buildings, board (Ficha), units

**Status:** done

- [x] Armaria abre com o Torreão, custa 400, ×1,4 a cada compra, e segue as recusas de Ameias
- [x] O dano das tropas e das Torres entra na camada dos multiplicadores; duas compras valem ×1,21 e multiplicam com o Arsenal
- [x] O Torreão, que não recebe Melhorias, recebe a Armaria: comprar qualquer um dos dois depois do outro atualiza o dano dele
- [x] A compra vale na Batalha do mesmo dia, inclusive para Torres já no Tabuleiro
- [x] A cura dos monges e o dano dos Poderes não mudam
- [x] A Ficha de construção de tropa e de Torre mostra o multiplicador com a origem "Armaria"; o texto do Torreão no painel diz quanto ele é multiplicado
- [x] Cenários no `Sim`: recusada sem o Torreão; dano de tropa, de Torre e do Torreão com duas compras
- [x] As demos `works` e `reign-works` mostram Armaria ao lado do Torreão
- [x] GDD: a linha de Armaria e a frase do Torreão atualizadas em "Obras do Castelo" (vai no fechamento da etapa, num commit só de documentos)

## Notas

- Decisão do dono do projeto: Armaria não vale para as tropas convertidas (Vira-casaca), como as Melhorias.
