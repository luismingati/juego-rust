# 12: Arrendada

**What to build:** a carta Arrendada custa um terço e cobra 5 de ouro em cada Espólio, enquanto estiver em jogo. O ouro para em zero e nunca vira dívida.

**Blocked by:** 09 (Selos em Decretos e Poderes)

**Bloqueio externo:** nenhum

**Área de código:** cards, economy, rounds (Espólio), ui (resumo do Espólio)

**Status:** done

- [x] Vale para construção, Melhoria, Decreto e Poder. Preço de um terço, arredondado para cima; a cobrança e a fração são números do `Balance`
- [x] No Espólio, a cobrança vem depois do ouro da rodada, dos Juros e da Dourada, e para em zero
- [x] O resumo do Espólio mostra a cobrança numa linha própria, com o que foi cobrado de fato. Ela não diminui o ouro ganho da run nem a Façanha
- [x] A cobrança acaba quando a construção ou Melhoria sai do Tabuleiro ou quando o Poder é descartado; no Decreto, nunca acaba
- [x] Passa ao subir o nível de uma construção sem Selo, pelo preço de um terço, e fica no Lote transformado em Lendária
- [x] O Espelho que copia uma Melhoria Arrendada não cobra
- [x] Cenários no `Sim`: preço nos quatro tipos; cobrança com ouro de sobra, com menos de 5 e com zero; várias juntas; Dourada e Arrendada no mesmo Espólio, com pouco ouro; o descarte do Poder para a cobrança
- [x] A Arrendada entra no sorteio e aparece no GDD

## Notas

- O GDD, o GLOSSARY e a frase da demo no CLAUDE.md entram no lote de documentação do fim da etapa.
