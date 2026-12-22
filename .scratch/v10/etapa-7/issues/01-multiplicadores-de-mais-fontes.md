# 01: Multiplicadores de vida e de mais fontes

**What to build:** prefactor, sem mudar nenhum número do jogo. Hoje a camada dos multiplicadores só tem dano e só recebe Melhorias da Área de influência, a mesma conta da vida é refeita ao entrar a tropa, e o bônus das Torres só é recalculado quando o Tabuleiro ou os Decretos mudam. A camada passa a ter também vida e a juntar num lugar só tudo o que multiplica uma construção, para receber depois as Obras, o número de Demolições e a Lendária da própria construção.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** board, units (vida ao entrar em campo)

**Status:** done

- [x] A camada dos multiplicadores tem dano e vida; a vida multiplica depois da soma, como o dano, e sem fonte vale 1
- [x] Esquadrão, Torre e Ficha leem os multiplicadores da mesma função, que recebe o estado da run de que as fontes precisam
- [x] Acrescentar uma fonte que não é Melhoria pede uma mudança só nessa função, e o bônus das Torres é recalculado quando a fonte muda, mesmo sem mudar o Tabuleiro
- [x] A tropa entra em campo com a vida cheia já multiplicada, aplicada uma vez só, e quem volta à vida mantém o mesmo máximo
- [x] A Grande obra continua sem ampliar multiplicadores
- [x] A Ficha sabe mostrar um multiplicador de vida ao lado do de dano, na mesma cor e com a origem
- [x] Testes puros da conta de vida; cenário no `Sim` com o Arsenal igual a antes; nenhum teste atual muda de número
- [x] Nenhuma mudança no GDD: não há regra nova

## Notas

- As fontes saem todas de `multiplier_sources`, em `src/board/multipliers.rs`; o estado da run que elas leem entra por `RunSources`.
