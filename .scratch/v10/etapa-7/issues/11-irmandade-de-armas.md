# 11: Irmandade de armas

**What to build:** a primeira Fusão com uma Planta como Ingrediente: Fileira formada + Vanguarda. O jogador escolhe qual construção da Fileira se transforma, e todas as daquela Fileira lutam no nível da maior.

**Blocked by:** 02 (Catálogo de Fusões pronto para crescer)

**Bloqueio externo:** etapa 2, 06 (Fileira e Praça); etapa 2, 07 (Guarnição)

**Encaixe:** etapa 2: a função pura que lê a Fileira formada e os Lotes dela, e o nível de luta da Guarnição separado do nível pago

**Área de código:** cards, board

**Status:** ready-for-agent

- [ ] Com os Ingredientes reunidos, a carta vem como carta a mais na Mão seguinte, com o preço e as regras das outras Lendárias, e jogá-la transforma o Lote; cenário no `Sim`
- [ ] Dica, revelação, tom roxo, fita com o nome e chave no Perfil funcionam para ela; a dica cobre todos os Ingredientes que são carta
- [ ] Existe um Ingrediente novo, a Planta formada, lido pela mesma função pura das Plantas; no Códice e na dica ele aparece como "Fileira formada"
- [ ] Os Lotes destacados são todos os das Fileiras formadas que ainda não têm Lendária, e o jogador escolhe um; a construção não precisa estar no nível 3
- [ ] As construções da Fileira que contém a transformada lutam no nível da maior: só tropas e atributos, sem mudar preço de nível nem abrir Aprimoramento, Especialização, Doutrina ou Ápice
- [ ] Quando a construção recebe também a Guarnição, vale o maior dos dois níveis, sem somar
- [ ] Se a Fileira se desfizer com a Lendária na Mão ou na Reserva, a carta fica apagada com "Falta a Fileira", e refazer o desenho libera; o mesmo vale quando toda a Fileira já tem Lendária, com o motivo certo
- [ ] Depois de jogada, o efeito para quando a transformada sai da Fileira ou o desenho se desfaz, e volta quando ele se refaz
- [ ] A Ficha mostra o nível de luta e a origem "Irmandade de armas"
- [ ] Cenários no `Sim`: transformar uma construção à escolha; a menor gera o Esquadrão da maior; desfazer e refazer a Fileira com a carta na Mão e depois de jogada; Guarnição e Irmandade juntas
- [ ] Testes puros dos Ingredientes com Planta
- [ ] GDD: a Planta como Ingrediente nas regras de Fusões e a linha na tabela, na forma definitiva; o glossário já traz Planta em Ingrediente e só é conferido
