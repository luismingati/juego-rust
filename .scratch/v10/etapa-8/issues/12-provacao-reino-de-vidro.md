# 12: Provação: Reino de vidro

**What to build:** o castelo tem metade da vida, e nada o cura. O jogador não recebe carta nem prêmio que só serviria para curá-lo.

**Blocked by:** 01: A run guarda Casa, regra e Provação; 02: Preço e sorteio de cartas seguem as regras da run

**Bloqueio externo:** nenhum

**Encaixe:** A cura da Abadessa está no ticket 18

**Área de código:** buildings (castelo e Obras), cards, rounds (prêmio), meta

**Status:** done

- [x] A vida máxima do castelo é metade, depois de Brasão e Relíquias
- [x] Toda cura do castelo passa por um ponto só, que a recusa nesta Provação: carta, prêmio do Espólio, Casa da Fé, Obra e Procissão, se ela já existir
- [x] O Reparo do castelo não sai em nenhum sorteio; a Procissão também não, porque só cura o castelo
- [x] O prêmio de reparo do Espólio não é oferecido, e um já prometido vira o ouro maior, como hoje quando não cabe
- [x] Muralhas reforçadas aumenta só a vida máxima, sem curar, e o painel do Castelo avisa antes da compra
- [x] A recuperação do castelo da regra original da Fé não funciona, e a tela do Conselho não promete o contrário no resumo da run
- [x] Tropas continuam sendo curadas normalmente
- [x] Cenários no `Sim`: o castelo começa com metade; o Espólio com a Casa da Fé não o cura; o Reparo não aparece em cem Mãos com o castelo ferido; a Obra não cura
- [ ] GDD: a regra e a exceção da Obra na seção definitiva

## Notas

- O ponto único é `healed_castle` (buildings); carta, prêmio, Casa da Fé, Obra e Procissão passam por ele, e a Abadessa (18) deve passar também.
- O resumo da run no Conselho só nomeia Casa, Brasão, Provação e Relíquias, então não promete cura.
