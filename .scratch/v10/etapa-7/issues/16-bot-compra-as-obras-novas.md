# 16: Bot compra as Obras de segundo grau

**What to build:** as três políticas do bot gastam o ouro do Reinado nas quatro Obras novas, para a medição mostrar se elas resolvem o ouro parado.

**Blocked by:** 04 (Armaria), 05 (Chancelaria), 06 (Casa dos selos)

**Bloqueio externo:** nenhum

**Área de código:** bot

**Status:** ready-for-agent

- [ ] A gulosa e a poupadora compram, depois das Obras atuais, a mais barata das novas que couber no ouro que cada uma aceita gastar
- [ ] Na Casa dos selos, as duas põem Gêmea na carta mais cara da Reserva que aceita Gêmea e ainda não a tem; sem carta possível, pulam essa Obra e olham a próxima
- [ ] A aleatória sorteia entre as compras válidas, com carta e Selo sorteados na Casa dos selos
- [ ] A escolha de Decreto da Chancelaria é respondida como a pós-elite, e o bot não tenta uma segunda compra no dia
- [ ] O relatório mostra as compras de cada uma das quatro Obras
- [ ] Testes da política: ordem de preço, condição não cumprida, Reserva sem carta possível; cenário no `Sim` com o bot rico no Reinado comprando as quatro sem travar
- [ ] Uma run inteira por política termina sem parar no Reinado, e a mesma seed repete o resultado
- [ ] GDD: a linha das Obras de segundo grau na tabela do bot vai para a forma definitiva
