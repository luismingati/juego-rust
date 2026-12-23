# 10: Provação: Peso do ouro

**What to build:** nenhum golpe do jogador causa mais dano que o ouro guardado naquele momento, com mínimo de 10. O limite aparece na Batalha e sobe com o ouro dos abates.

**Blocked by:** 01: A run guarda Casa, regra e Provação

**Bloqueio externo:** nenhum

**Área de código:** units (ponto único de dano), ui (Batalha), debug (demo)

**Status:** done

- [x] O limite age no ponto único de dano, depois das reduções do alvo e antes do Escudo e das reações
- [x] Vale para golpes de tropas, Torres, Torreão e Poderes contra inimigos; o dano dos inimigos nas tropas e no castelo não é limitado
- [x] Reações em cadeia (explosões, Golpe de misericórdia, Brasas) e a Exaustão ficam de fora
- [x] A flecha que atinge vários alvos aplica o limite em cada um, não na soma
- [x] A morte instantânea do Ápice da Arquearia também respeita o limite: se o ouro não cobre a vida que resta, ela tira só o limite
- [x] O limite é lido no momento do golpe: ganhar ouro na mesma Batalha o aumenta, e com menos de 10 de ouro vale 10
- [x] Durante a Batalha, a tela mostra o limite atual e o atualiza com o ouro
- [x] A Façanha Maior golpe registra o dano já limitado
- [x] Cenários no `Sim`: com 30 de ouro nenhum golpe passa de 30; ganhar ouro sobe o limite; uma explosão em cadeia passa dele; sem a Provação, nada muda
- [x] Demo nova `trial-weight`, com o limite na tela em plena Batalha, na lista do `CLAUDE.md`
- [x] GDD: a regra na seção definitiva, com a nota da morte instantânea

## Notas

- O limite entra no `HitLedger`, que todo golpe já recebia, e lê o ouro na hora. Só as reações ficam de fora; a flecha de um arqueiro que já morreu também é limitada.
- O dano a mais dos caçadores já era um segundo golpe no jogo; cada um respeita o limite por si.
