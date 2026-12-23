# 07: Cartas exclusivas: Mesada e Procissão

**What to build:** as duas cartas exclusivas que faltam. Mesada (Moeda): a primeira carta jogada em cada Planejamento custa metade. Procissão (Fé): cada monge vivo no fim da Batalha cura 1% da vida do castelo.

**Blocked by:** 06: Cartas exclusivas: Muralha viva e Olho de águia

**Bloqueio externo:** nenhum

**Área de código:** cards, rounds (fim da Batalha), ui (Mão)

**Status:** done

- [x] Mesada: a primeira carta jogada no dia, da Mão ou da Reserva, custa metade; a Mão mostra o preço reduzido antes, e o normal depois; o desconto volta no Planejamento seguinte
- [x] Mesada: jogar a própria Mesada no dia conta como a primeira carta; guardar na Reserva e trocar a Mão não gastam o desconto
- [x] Mesada: cada cópia a mais estende o desconto a mais uma carta do dia
- [x] Mesada: a conta entra depois de Casa e Selo e antes da Inflação, na função única de preço
- [x] Procissão: no fim da Batalha, cada monge aliado vivo cura 1% da vida máxima do castelo por cópia, sem passar do máximo e sem reviver um castelo caído
- [x] Procissão vale depois do dano do Vazamento
- [x] Primeira estimativa: Incomuns de 35; números no `Balance`
- [x] Cenários no `Sim`: um por carta, mais a Mesada com carta da Reserva; as duas seguem a condição de Casa e de 3 vitórias
- [x] GDD: as duas cartas na tabela definitiva

## Notas

- A Procissão corre ao sair da Batalha, depois do Vazamento e antes de as tropas saírem do campo.
