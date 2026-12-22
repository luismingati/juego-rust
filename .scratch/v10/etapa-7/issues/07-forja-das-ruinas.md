# 07: Forja das ruínas

**What to build:** uma Lendária feita com Forja + Espólio das ruínas. As construções na Cruz dela ganham um multiplicador próprio de dano que cresce 10 pontos a cada Demolição da run.

**Blocked by:** 01 (Multiplicadores de vida e de mais fontes), 02 (Catálogo de Fusões pronto para crescer)

**Bloqueio externo:** etapa 1, 15 (Decreto Espólio das ruínas)

**Encaixe:** etapa 1: Demolição com o número da run que conta só o que já passou por uma Batalha, e o Decreto Espólio das ruínas

**Área de código:** cards, board

**Status:** done

- [x] Com os Ingredientes reunidos, a carta vem como carta a mais na Mão seguinte, com o preço e as regras das outras Lendárias, e jogá-la transforma o Lote; cenário no `Sim`
- [x] Dica, revelação, tom roxo, fita com o nome e chave no Perfil funcionam para ela; a dica cobre todos os Ingredientes que são carta
- [x] O multiplicador é 1 + 0,1 por Demolição que conta, sem teto, e vale para tropas e Torres na Cruz; o bônus normal da Forja continua na soma
- [x] As Demolições feitas antes da Fusão contam, inclusive as de antes do Decreto; demolir algo jogado no mesmo dia não conta
- [x] A Grande obra amplia só o bônus da Forja; o Espelho copia a transformação inteira; onde a Melhoria conta duas vezes, o multiplicador entra duas vezes, como o Arsenal
- [x] Mover a Forja das ruínas leva o efeito; demoli-la acaba com ele, e ela não volta na run
- [x] A Ficha mostra o multiplicador atual, o número de Demolições e a origem; a Ficha da própria Melhoria diz quanto ela multiplica hoje
- [x] Cenários no `Sim`: dez Demolições, parte antes e parte depois da Fusão, dobram o dano de uma tropa e de uma Torre na Cruz; uma construção fora da Cruz não muda
- [x] GDD: a linha na tabela de Fusões e as regras dela na forma definitiva (vai no fechamento da etapa, num commit só de documentos)

## Notas

- A Ficha da construção mostra a origem e as Demolições entre parênteses; a Ficha da própria Melhoria ganha a linha "Multiplicador de dano hoje".
- A carta entra no catálogo antes da Irmandade de armas, para seguir a ordem da tabela do GDD.
