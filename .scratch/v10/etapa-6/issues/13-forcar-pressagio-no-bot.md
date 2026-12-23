# 13: Forçar um Presságio no bot

**What to build:** o comando do bot aceita o nome de um Presságio e joga todas as runs com ele, e o relatório compara a vitória com a da mesma política sem forçar.

**Blocked by:** 01 (O Presságio na fila e a primeira Mão que espera)

**Bloqueio externo:** etapa 8, 15 (O bot joga com uma Provação forçada)

**Encaixe:** etapa 4: o argumento de forçar no comando do bot e a comparação forçada contra comum no relatório, nas mesmas seeds

**Área de código:** bot e o comando do bot

**Status:** done

- [x] O argumento de forçar aceita os oito Presságios pelo nome; um nome desconhecido dá erro com a lista dos aceitos
- [x] Forçar ignora a liberação do Perfil e o sorteio, e vale para qualquer política
- [x] O relatório mostra vitória e rodada final com e sem o Presságio, nas mesmas seeds, e a diferença em pontos
- [x] Sem o argumento, o relatório da gulosa e o da poupadora ficam iguais aos de antes
- [x] Testes: forçar cada um dos oito joga uma run até o fim com ele ativo, e a mesma seed dá a mesma run
- [x] `CLAUDE.md` e GDD descrevem o argumento

## Notas para quem implementa

- Se um Presságio ainda não tem efeito no jogo, o comando avisa em vez de medir uma run comum.

## Notas

- Como os oito têm efeito, o aviso de Presságio sem efeito não foi preciso.
- Dá para forçar uma Provação e um Presságio juntos, repetindo `--force`.
- GDD e glossário fechados no fim da etapa. As frases do `CLAUDE.md` estão em `.scratch/v10/demos/`, e o coordenador as junta no fim da v10.
