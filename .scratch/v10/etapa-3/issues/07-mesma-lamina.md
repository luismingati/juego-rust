# 07: Mesma lâmina

**What to build:** um Decreto da Roxa que faz todas as tropas que atacam usarem o dano do Esquadrão mais forte, para concentrar tudo num Lote render no exército inteiro.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão)

**Bloqueio externo:** nenhum

**Área de código:** cards, units, board, ui

**Status:** done

- [x] Rara, 60. O dano copiado é o da construção, com nível, bônus somados e multiplicadores. Entra o maior entre os Esquadrões com tropa viva
- [x] Os fatores de cada tropa (Fúria, Pacto de sangue, Santuário e outros Decretos de dano) entram depois, por cima do dano copiado
- [x] Quando a última tropa do Esquadrão mais forte cai, vale na hora o próximo. Se uma tropa dele volta à vida, ele vale de novo
- [x] Monges não entram na conta nem recebem dano. Torres ficam de fora. Tropas com o maior dano não mudam
- [x] Não acumula: com ela ativa, não é mais oferecida e não aparece na Cópia régia, que continua funcionando com os outros Decretos
- [x] A Ficha mostra de qual Lote vem o dano no Planejamento
- [x] A escolha do mais forte é função pura e não pesa por quadro com 250 tropas
- [x] Cenários no `Sim`: um Quartel fraco bate com o dano do forte; quando o forte cai, passa ao próximo; a Fúria aumenta só a tropa ferida; a carta não volta à Mão com ela ativa
- [x] GDD: a carta vai para a seção de Cartas

## Notas

- O dano copiado é o da tropa da construção com o bônus dela, sem os fatores de cada tropa, que entram por cima.
- GDD, glossário e a lista de demos do CLAUDE.md são escritos de uma vez no fechamento da etapa; os itens de documento valem por essa entrega.
