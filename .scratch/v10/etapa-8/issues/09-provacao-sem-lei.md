# 09: Provação: Sem lei

**What to build:** na Provação Sem lei não existe Decreto na run. Um filtro único diz que Decretos não podem sair, e cada lugar que daria um dá outra coisa.

**Blocked by:** 01: A run guarda Casa, regra e Provação; 02: Preço e sorteio de cartas seguem as regras da run

**Bloqueio externo:** nenhum

**Encaixe:** Pactos, cartas de Facção e Chancelaria estão nos tickets 17 a 19

**Área de código:** cards, rounds (prêmio do Espólio e pós-elite), meta (Selo Real), ui (Espólio)

**Status:** done

- [x] Nenhum Decreto aparece na Mão, na troca de Mão, na Rara garantida nem como prêmio; o mesmo vale para as cartas exclusivas das Casas, que são Decretos; um teste passa por cem Mãos
- [x] O prêmio de Decreto do Espólio vira "Expandir território" ou, com o Tabuleiro cheio, 1 Rara; a carta do Espólio já mostra o prêmio trocado
- [x] Se o prêmio virar impossível até a entrega, a troca é refeita pela mesma regra de prêmio possível, sem cair num Decreto
- [x] A escolha de Decreto pós-elite, também a dos Chefes do Reinado, não abre: a Mão daquele dia traz 1 Rara garantida
- [x] Quando a Rara da elite e a Rara do prêmio do Espólio caem no mesmo dia, a Mão traz as duas
- [x] O Selo Real aparece apagado no Conselho, com o motivo, e sai da run se já estava equipado, do mesmo jeito das Relíquias de Juros do ticket 05 (quem chegar primeiro cria essa forma única de apagar uma Relíquia); continua podendo sair no Tributo
- [x] A Égide da regra alternativa da Fé continua valendo
- [x] O bot joga uma run inteira na Provação sem ficar preso
- [x] Cenários no `Sim`: vencer a elite dá a Rara e não abre escolha; o prêmio vira expansão e, com 5×5, Rara; a lista de Decretos fica vazia até o fim
- [x] Funções puras: a troca de cada prêmio, com os limites do estado atual
- [ ] GDD: a regra e as trocas na seção definitiva

## Notas

- A Rara da elite fica prometida em `RareOwed` e é entregue junto com o prêmio do Espólio, por `with_rare_cards`.
- Uma expansão que ficou impossível até a entrega vira Rara nesta Provação, e não o ouro maior.
- O Selo Real apagado no Conselho já veio no ticket 13.
