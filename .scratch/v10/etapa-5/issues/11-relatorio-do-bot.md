# 11: Embargo e Arca no relatório do bot

**What to build:** o relatório do bot de balanceamento mostra quanto cada Embargo pesa e quantos níveis as Arcas dão.

**Blocked by:** 03 (Embargo anunciado, com Portões fechados), 08 (Arca: níveis de graça depois do Decreto)

**Bloqueio externo:** nenhum

**Área de código:** bot

**Status:** done

- [x] Para cada Embargo, o relatório mostra quantas Batalhas o tiveram e em quantas a Onda foi eliminada ou o Chefe caiu, separando elites e Chefes do Reinado
- [x] Um Embargo que nunca saiu aparece com zero, sem quebrar a tabela, e os que forem ligados depois entram sozinhos
- [x] Para as Arcas: quantas abriram, quantos níveis deram no total e a média por run
- [x] O nível dado pela Arca não conta como compra de nível, e as construções que chegam aos níveis 5 e 8 por ela contam nos marcos de nível
- [x] A mesma seed com a mesma política continua dando a mesma run
- [x] Testes do relatório com runs de exemplo e um de uma run curta no `Sim`
- [x] O parágrafo do bot no `CLAUDE.md` cita as linhas novas _(a frase está em `.scratch/v10/demos/`; o coordenador a junta ao `CLAUDE.md`)_
