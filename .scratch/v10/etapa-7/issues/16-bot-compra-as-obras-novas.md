# 16: Bot compra as Obras de segundo grau

**What to build:** as três políticas do bot gastam o ouro do Reinado nas quatro Obras novas, para a medição mostrar se elas resolvem o ouro parado.

**Blocked by:** 04 (Armaria), 05 (Chancelaria), 06 (Casa dos selos)

**Bloqueio externo:** nenhum

**Área de código:** bot

**Status:** done

- [x] A gulosa e a poupadora compram, depois das Obras atuais, a mais barata das novas que couber no ouro que cada uma aceita gastar
- [x] Na Casa dos selos, as duas põem Gêmea na carta mais cara da Reserva que aceita Gêmea e ainda não a tem; sem carta possível, pulam essa Obra e olham a próxima
- [x] A aleatória sorteia entre as compras válidas, com carta e Selo sorteados na Casa dos selos
- [x] A escolha de Decreto da Chancelaria é respondida como a pós-elite, e o bot não tenta uma segunda compra no dia
- [x] O relatório mostra as compras de cada uma das quatro Obras
- [x] Testes da política: ordem de preço, condição não cumprida, Reserva sem carta possível; cenário no `Sim` com o bot rico no Reinado comprando as quatro sem travar
- [x] Uma run inteira por política termina sem parar no Reinado, e a mesma seed repete o resultado
- [x] GDD: a linha das Obras de segundo grau na tabela do bot vai para a forma definitiva (vai no fechamento da etapa, num commit só de documentos)

## Notas

- Cada par de carta e Selo é uma compra válida no sorteio da aleatória, como cada Lote é uma jogada válida.
- A run inteira de cada política e a repetição da seed são conferidas pelos testes do condutor e pela medição do ticket 18.
