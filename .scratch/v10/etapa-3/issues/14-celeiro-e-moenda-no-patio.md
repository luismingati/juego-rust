# 14: Celeiro e Moenda no Pátio

**What to build:** a Planta Pátio dobra o bônus do Celeiro e da Moenda que estão no meio dela, sem fazer o acúmulo andar mais rápido.

**Blocked by:** 09 (Celeiro); 10 (Moenda)

**Bloqueio externo:** etapa 2, 08 (Pátio)

**Encaixe:** etapa 2: a Planta Pátio formada e valendo no cálculo da Área de influência

**Área de código:** board, ui

**Status:** done

- [x] Com o Celeiro no meio de um Pátio, o Esquadrão de cima recebe o dobro das tropas acumuladas. Desfazer o Pátio volta ao valor normal, sem perder o acumulado
- [x] Com a Moenda no meio, as Torres da Cruz recebem o dobro do dano acumulado
- [x] O Pátio não dobra Ondas contadas nem tropas sacrificadas
- [x] O Pátio e a Gêmea se multiplicam pela regra da etapa 2, e um teste cobre os dois juntos se os Selos já existirem
- [x] A Ficha mostra o valor dobrado com a origem e o acumulado sem dobrar
- [x] Cenários no `Sim`: Celeiro e Moenda dentro e fora do Pátio, com a mesma quantidade acumulada depois de uma Batalha
- [x] GDD: a regra fica junto das duas cartas

## Notas

- O Pátio dobra o que a carta dá, pela mesma `times_counted` das outras Melhorias; o contador só soma uma vez.
- Um Celeiro no meio do Pátio conta 2 vezes na Ficha, com o acumulado sem dobrar ao lado.
- Os Selos ainda não existem: o teste do Pátio junto com a Gêmea fica no ticket 13.
- GDD, glossário e a lista de demos do CLAUDE.md são escritos de uma vez no fechamento da etapa; os itens de documento valem por essa entrega.
