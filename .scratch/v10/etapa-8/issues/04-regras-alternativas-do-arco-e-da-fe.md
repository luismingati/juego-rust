# 04: Regras alternativas do Arco e da Fé

**What to build:** com a regra alternativa, a Casa do Arco começa com uma Torre no lugar da Arquearia e dá +20% de alcance às Torres; a Casa da Fé começa com o efeito da Égide, e os monges curam 25% menos. A regra original da Casa sai.

**Blocked by:** 01: A run guarda Casa, regra e Provação

**Bloqueio externo:** nenhum

**Área de código:** meta, board (construção inicial, Ficha), buildings (Torre), units (Escudo e cura)

**Status:** done

- [x] Arco: a run começa com uma Torre no centro, e as Torres têm +20% de alcance, somado aos bônus de Farol; os arqueiros não ganham alcance; o Torreão não muda
- [x] Arco: a primeira Batalha funciona sem nenhum Esquadrão, da Formação ao fim; um cenário no `Sim` joga a Onda do dia 1 só com a Torre
- [x] Arco: a Pedra Fundamental põe a Torre inicial no nível 2 e abre o Aprimoramento dela
- [x] Fé: a cura que sobra vira Escudo desde o dia 1, com o limite de uma Égide, sem o Decreto na lista
- [x] Fé: a Égide da Casa não é Decreto ativo: não aparece na tela final, não pode ser copiada pela Cópia régia, não conta como carta de Cura e não serve de Ingrediente do Baluarte sagrado
- [x] Fé: o Decreto Égide continua saindo e soma o limite dele ao da Casa
- [x] Fé: os monges curam 25% menos, e o castelo não recupera vida no Espólio
- [x] A Ficha mostra a origem de cada bônus (Casa do Arco no alcance da Torre, Casa da Fé na cura e no limite do Escudo)
- [x] Um cenário no `Sim` por Casa mostra o efeito da alternativa e a falta da original
- [x] Os números ficam no `Balance`, e o texto da regra é lido deles
- [ ] GDD: as duas regras passam para a seção definitiva das Casas

## Notas

- A Ficha mostra a origem só dos bônus da regra alternativa; a original continua sem linha própria, como antes.
- `aegis_cap` soma as cópias do Decreto e a Égide da Casa num ponto só; a lista de Decretos não muda.
- Um Tabuleiro só com Torres não conta como "tropas eliminadas": a Batalha segue até a Onda cair ou o castelo cair, com a Exaustão de sempre. Sem Torre nem Esquadrão, o Vazamento continua imediato.
