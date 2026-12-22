# 14: Celeiro e Moenda no Pátio

**What to build:** a Planta Pátio dobra o bônus do Celeiro e da Moenda que estão no meio dela, sem fazer o acúmulo andar mais rápido.

**Blocked by:** 09 (Celeiro); 10 (Moenda)

**Bloqueio externo:** etapa 2, 08 (Pátio)

**Encaixe:** etapa 2: a Planta Pátio formada e valendo no cálculo da Área de influência

**Área de código:** board, ui

**Status:** ready-for-agent

- [ ] Com o Celeiro no meio de um Pátio, o Esquadrão de cima recebe o dobro das tropas acumuladas. Desfazer o Pátio volta ao valor normal, sem perder o acumulado
- [ ] Com a Moenda no meio, as Torres da Cruz recebem o dobro do dano acumulado
- [ ] O Pátio não dobra Ondas contadas nem tropas sacrificadas
- [ ] O Pátio e a Gêmea se multiplicam pela regra da etapa 2, e um teste cobre os dois juntos se os Selos já existirem
- [ ] A Ficha mostra o valor dobrado com a origem e o acumulado sem dobrar
- [ ] Cenários no `Sim`: Celeiro e Moenda dentro e fora do Pátio, com a mesma quantidade acumulada depois de uma Batalha
- [ ] GDD: a regra fica junto das duas cartas
