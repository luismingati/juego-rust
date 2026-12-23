# 09: Segunda vida

**What to build:** com Segunda vida, cada tropa tem metade da vida e volta uma vez por Batalha, somada às voltas do Cemitério.

**Blocked by:** 01 (O Presságio na fila e a primeira Mão que espera)

**Bloqueio externo:** nenhum

**Área de código:** units, board

**Status:** done

- [x] A vida máxima de cada tropa cai pela metade depois de todos os bônus (Muralha, Casa, Relíquias, nível)
- [x] Cada tropa de Esquadrão ganha uma volta por Batalha, somada às do Cemitério e da Legião dos Mártires, pelo mesmo caminho que já existe; volta com a vida máxima, que é a metade
- [x] A volta existe também sem nenhuma Melhoria no Tabuleiro, e a Grande obra não a multiplica
- [x] O que reage à morte e à volta de uma tropa (Mártires, Morte explosiva, Relicário) funciona como com o Cemitério
- [x] Cenários no `Sim`: uma tropa morre, volta uma vez e morre de vez; com Cemitério volta duas; a vida máxima é a metade; inimigos e Torres não mudam; a Batalha seguinte devolve a volta
- [x] A Ficha mostra a vida pela metade e os Retornos, citando o Presságio
- [x] Segunda vida ligado no sorteio (continua pedindo o marco do Perfil), com os números no `Balance`, e a linha dele no GDD definitivo

## Notas

- GDD e glossário fechados no fim da etapa. As frases do `CLAUDE.md` estão em `.scratch/v10/demos/`, e o coordenador as junta no fim da v10.
