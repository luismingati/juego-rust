# 04: Níveis de graça numa construção

**What to build:** prefactor. Uma função única sobe um ou mais níveis de uma construção sem cobrar, abaixo e acima do nível 3, e deixa abertas as escolhas dos níveis alcançados. Hoje o nível até o 3 e o nível pago seguem caminhos separados. Serve à Vidente, ao Mestre de obras e, na etapa 5, à Arca. É o único ticket dessa função: o da etapa 5 foi juntado aqui.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** board

**Status:** ready-for-agent

- [ ] Subir por carta, por ouro e de graça usam a mesma função de "ganhar N níveis"; preço e validação ficam fora dela
- [ ] Se uma função assim já tiver chegado com o Selo Fincada (etapa 1), ela é ampliada, e não duplicada
- [ ] Uma escolha ainda pendente na construção não impede o nível de graça e não se perde; a compra com ouro continua recusando, como hoje
- [ ] Do nível 1 para o 2, o nível de graça sorteia o Aprimoramento como a carta faz; preço, recusas e textos do nível comprado não mudam
- [ ] Alcançar os níveis 2, 3 e 5 de uma vez deixa Aprimoramento, Especialização e Doutrina pendentes, que abrem uma por uma na ordem da fila; o Ápice alcançado dispara o aviso dele
- [ ] O Alojamento não passa do nível 3, e uma função pura diz quantos níveis cada construção ainda pode ganhar
- [ ] Construção transformada em Lendária sobe como as outras e continua Lendária
- [ ] Testes puros: do 1 ao 3, do 2 ao 4, do 4 ao 5, Alojamento no teto; e um cenário no `Sim` em que +2 níveis abrem duas escolhas seguidas e travam só o "Batalhar"
- [ ] Os testes atuais de nível por carta e de nível pago continuam passando
