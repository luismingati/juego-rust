# 08: Duas Investidas simultâneas

**What to build:** quando duas Investidas chegam ao mesmo tempo por entradas diferentes, a Linha de frente se divide em dois grupos, proporcionalmente ao Peso de cada Investida. A Retaguarda acompanha o grupo maior. Quando uma das ameaças acaba, os grupos se juntam de novo numa linha única.

**Blocked by:** 03 (Zona de interceptação e defesa do castelo), 07 (IA inimiga simétrica e contorno pelas pontas)

**Status:** ready-for-agent

- [ ] Função pura de divisão proporcional ao Peso, com testes: proporção, arredondamento, pelo menos uma unidade por ameaça quando houver tropas suficientes
- [ ] Teste no `Sim`: duas Investidas por entradas diferentes fazem a frente se dividir, com mais Peso no grupo diante da Investida mais pesada
- [ ] Teste no `Sim`: a Retaguarda fica com o grupo maior
- [ ] Teste no `Sim`: quando uma Investida acaba, os grupos se reúnem numa linha única
- [ ] Captura com o Brasão III (segunda entrada desde a rodada 1) mostrando as duas frentes
