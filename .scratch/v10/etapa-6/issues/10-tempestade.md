# 10: Tempestade

**What to build:** com Tempestade, a run começa com um Poder aleatório, cada Poder recupera um uso a cada 30 s de Batalha contados do Grito, e as tropas causam 20% menos dano.

**Blocked by:** 01 (O Presságio na fila e a primeira Mão que espera)

**Bloqueio externo:** nenhum

**Encaixe:** O Pacto que tira um uso (etapa 4) fica no ticket 12.

**Área de código:** cards, units, ui, bot

**Status:** ready-for-agent

- [ ] Escolher a Tempestade dá um Poder sorteado entre todos, antes da primeira Mão, já com os usos normais dele
- [ ] A cada 30 s de luta depois do Grito, cada Poder recupera 1 uso, sem passar do máximo dele; espaço vazio não conta, e um Poder cheio não acumula para depois
- [ ] O relógio não anda na Formação nem na Pausa, começa do zero em cada Batalha e continua na Exaustão
- [ ] As tropas causam 20% menos dano em qualquer golpe; Torres, castelo e Poderes não mudam
- [ ] Os botões dos Poderes mostram o uso que voltou e quanto falta para o próximo
- [ ] Cenários no `Sim`: a run começa com um Poder; um uso gasto volta aos 30 s e não aos 29; sem gastar, o total não passa do máximo; a tropa causa 80% do dano, e a Torre, 100%
- [ ] O bot solta de novo os Poderes que recuperam uso durante a Batalha. Sem Tempestade nenhum uso volta, então a linha de base não muda
- [ ] Tempestade ligada no sorteio (continua pedindo o marco do Perfil), com os números no `Balance`, e a linha dela no GDD definitivo

## Notas para quem implementa

- O bot hoje só usa Poderes no Grito. Sem a mudança, a medição da Tempestade mostraria só o custo.
