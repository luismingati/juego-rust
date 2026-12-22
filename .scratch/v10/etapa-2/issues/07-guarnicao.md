# 07: Guarnição

**What to build:** uma construção cercada na Cruz por quatro iguais entre si, e diferentes dela, luta 2 níveis acima: gera mais tropas, mais fortes, ou rende mais, sem mudar preço nem abrir escolha.

**Blocked by:** 01 (Leitura das Plantas), 02 (Nível de luta separado do nível pago)

**Bloqueio externo:** nenhum

**Área de código:** board

**Status:** done

- [x] A construção do meio ganha +2 no nível de luta, e +1 por nível do tipo de Planta; as quatro em volta não ganham nada
- [x] Construção de tropa: Esquadrão, vida, dano e cura do nível de luta; Torre: dano; Mercado: renda; Alojamento: tropas, sem passar do nível 3
- [x] Preço do próximo nível, subir com carta, Aprimoramento, Especialização, Doutrina, Ápice e Ingredientes de Fusão continuam no nível pago
- [x] A Ficha mostra os dois níveis quando são diferentes (ex.: "Nível 3 · luta no 5") e "Guarnição" como origem; a fita no Tabuleiro mostra o nível pago
- [x] Cenários no `Sim`: uma Arquearia de nível 1 cercada por Quartéis entra com o Esquadrão do nível 3, e o preço não muda nem aparece escolha; uma de nível 3 cercada luta como nível 5 sem pedir Doutrina; o Mercado no meio rende como 2 níveis acima; um Alojamento de nível 3 não muda; desfazer a Guarnição volta ao nível pago; com a Planta no nível 1, são 3 níveis a mais
- [ ] GDD: a Guarnição passa para a forma definitiva, com os dois níveis explicados junto da regra de níveis _(documentos: feitos de uma vez no fim da etapa)_
