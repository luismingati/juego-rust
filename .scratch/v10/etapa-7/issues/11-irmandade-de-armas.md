# 11: Irmandade de armas

**What to build:** a primeira Fusão com uma Planta como Ingrediente: Fileira formada + Vanguarda. O jogador escolhe qual construção da Fileira se transforma, e todas as daquela Fileira lutam no nível da maior.

**Blocked by:** 02 (Catálogo de Fusões pronto para crescer)

**Bloqueio externo:** etapa 2, 06 (Fileira e Praça); etapa 2, 07 (Guarnição)

**Encaixe:** etapa 2: a função pura que lê a Fileira formada e os Lotes dela, e o nível de luta da Guarnição separado do nível pago

**Área de código:** cards, board

**Status:** done

- [x] Com os Ingredientes reunidos, a carta vem como carta a mais na Mão seguinte, com o preço e as regras das outras Lendárias, e jogá-la transforma o Lote; cenário no `Sim`
- [x] Dica, revelação, tom roxo, fita com o nome e chave no Perfil funcionam para ela; a dica cobre todos os Ingredientes que são carta
- [x] Existe um Ingrediente novo, a Planta formada, lido pela mesma função pura das Plantas; no Códice e na dica ele aparece como "Fileira formada"
- [x] Os Lotes destacados são todos os das Fileiras formadas que ainda não têm Lendária, e o jogador escolhe um; a construção não precisa estar no nível 3
- [x] As construções da Fileira que contém a transformada lutam no nível da maior: só tropas e atributos, sem mudar preço de nível nem abrir Aprimoramento, Especialização, Doutrina ou Ápice
- [x] Quando a construção recebe também a Guarnição, vale o maior dos dois níveis, sem somar
- [x] Se a Fileira se desfizer com a Lendária na Mão ou na Reserva, a carta fica apagada com "Falta a Fileira", e refazer o desenho libera; o mesmo vale quando toda a Fileira já tem Lendária, com o motivo certo
- [x] Depois de jogada, o efeito para quando a transformada sai da Fileira ou o desenho se desfaz, e volta quando ele se refaz
- [x] A Ficha mostra o nível de luta e a origem "Irmandade de armas"
- [x] Cenários no `Sim`: transformar uma construção à escolha; a menor gera o Esquadrão da maior; desfazer e refazer a Fileira com a carta na Mão e depois de jogada; Guarnição e Irmandade juntas
- [x] Testes puros dos Ingredientes com Planta
- [x] GDD: a Planta como Ingrediente nas regras de Fusões e a linha na tabela, na forma definitiva; o glossário já traz Planta em Ingrediente e só é conferido (vai no fechamento da etapa, num commit só de documentos)

## Notas

- Se a construção que se transforma ainda não está no nível 3, ela sobe de nível e ganha Especialização e Doutrina normalmente depois.
- "A maior" é o maior nível pago da Fileira. A Casa mantém o limite de luta que já tem com a Guarnição.
- Pelo desenho das Plantas, uma construção da Fileira nunca é o meio de uma Guarnição (o vizinho da Fileira é do mesmo tipo do meio). A regra do maior dos dois níveis está em `borrowed_levels`, com teste puro, sem cenário no `Sim`.
- O Mercado da Fileira também rende como no nível emprestado, igual ao que a Guarnição já faz.
- Quando a Fileira inteira já tem Lendária, o motivo é "A Fileira já tem Lendária".
