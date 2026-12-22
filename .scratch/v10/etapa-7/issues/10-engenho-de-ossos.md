# 10: Engenho de ossos

**What to build:** uma Lendária feita com Moenda + Pacto de sangue. O dano que a Moenda acumula passa a valer também para as tropas na Cruz, e não só para as Torres.

**Blocked by:** 02 (Catálogo de Fusões pronto para crescer)

**Bloqueio externo:** etapa 3, 10 (Moenda)

**Encaixe:** etapa 3: a Melhoria Moenda, com o sacrifício no Grito e o acumulado guardado na carta

**Área de código:** cards, board

**Status:** done

- [x] Com os Ingredientes reunidos, a carta vem como carta a mais na Mão seguinte, com o preço e as regras das outras Lendárias, e jogá-la transforma o Lote; cenário no `Sim`
- [x] Dica, revelação, tom roxo, fita com o nome e chave no Perfil funcionam para ela; a dica cobre todos os Ingredientes que são carta
- [x] O acumulado de antes da Fusão é mantido e vale na hora para tropas e Torres na Cruz, na camada dos bônus somados
- [x] O sacrifício no Grito continua igual, inclusive a regra de não haver sacrifício sem Torre na Cruz; o dano ganho já vale naquela Batalha também para as tropas
- [x] A Grande obra amplia o bônus das tropas como o das Torres, e o Espelho repete os dois
- [x] A Ficha de uma tropa na Cruz mostra o bônus com a origem "Engenho de ossos"
- [x] Cenários no `Sim`: o acumulado de uma Moenda aumenta o dano das tropas só depois da Fusão; o ganho do Grito vale na mesma Batalha; uma construção fora da Cruz não muda; mover a Melhoria leva o acumulado
- [x] GDD: a linha na tabela de Fusões e as regras dela na forma definitiva (vai no fechamento da etapa, num commit só de documentos)

## Notas

- O ganho do Grito é somado às tropas já em campo pela diferença do bônus antes e depois do sacrifício, então Pátio, Gêmea, Espelho e Grande obra valem igual.
