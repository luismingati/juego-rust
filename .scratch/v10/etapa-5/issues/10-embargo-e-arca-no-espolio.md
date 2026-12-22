# 10: Embargo e Arca na carta do Espólio

**What to build:** no Espólio antes de uma elite ou de um Chefe do Reinado, a carta única do inimigo mostra o Embargo do dia seguinte e promete o Decreto e a Arca como prêmio.

**Blocked by:** 03 (Embargo anunciado, com Portões fechados), 08 (Arca: níveis de graça depois do Decreto)

**Bloqueio externo:** etapa 3, 03 (A nova tela do Espólio)

**Encaixe:** etapa 3: a nova tela do Espólio, com a carta grande do dia de inimigo fixo e o botão "Continuar"

**Área de código:** ui (tela do Espólio), rounds, debug

**Status:** done

- [x] Na elite, o Embargo ocupa o lugar do Traço na carta, com ícone, nome e regra
- [x] No Chefe do Reinado, o Embargo aparece junto dos Traços permanentes
- [x] O prêmio mostra "1 Decreto entre 3" e "Arca" nos dias que dão os dois. O primeiro Chefe promete só o que ele dá, e a revanche do Reinado promete a Arca sem mostrar Embargo
- [x] O texto do prêmio lê a mesma regra que entrega a Arca, para a carta nunca prometer o que não vem
- [x] A carta com o Embargo de texto mais longo e 3 Traços permanentes cabe na tela, conferida por captura
- [x] Testes do conteúdo da carta para elite, Chefe do Reinado, primeiro Chefe e revanche
- [ ] GDD: a linha do dia de inimigo fixo vai para a seção definitiva da tela do Espólio _(vai no commit de documentos da etapa)_
