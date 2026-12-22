# 01: Linha de base da v10 e origem de cada desvio

**What to build:** a medição da v10 inteira antes de qualquer ajuste, para saber onde o jogo ficou fora das metas e qual conteúdo novo causou cada desvio. Nenhum número do jogo muda aqui.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** etapa 8, 20 (Medição da etapa 8)

**Encaixe:** etapas 1 a 8: todo o conteúdo da v10 implementado, com testes passando; o bot jogando o conteúdo novo; e a opção de forçar um Presságio ou um Pacto (etapas 4 e 6).

**Área de código:** nenhuma mudança que fique; o trabalho é rodar `bot`.

**Status:** ready-for-agent

- [ ] `.scratch/v10/baseline.txt` salvo antes de qualquer ajuste, com as três políticas, 1.000 runs cada, Brasão 0 e seeds 1 a 1000:
      `cargo run --release --features sim --example balance_bot -- --runs 1000 --policy todas --crest 0 --out .scratch/v10/baseline.txt`
- [ ] As notas dizem de qual commit saiu a linha de base
- [ ] Tabela nas notas comparando com `.scratch/v9/relatorio-final.txt`, por política: vitória, rodada final (média, mediana e maior), runs vencedoras que passaram do dia 50 e que chegaram ao 100, e ouro parado no Reinado
- [ ] Cada valor marcado como dentro ou fora das metas da tabela "Dificuldade": aleatória 1% a 5%, gulosa 38% a 48%, poupadora 25% a 35%; no Reinado, em cada política, no máximo 10% das vencedoras passam do dia 50 e nenhuma chega ao 100
- [ ] Para cada valor fora da meta, as notas dizem qual conteúdo novo puxou. A pista vem dos relatórios de fim de etapa; a prova, de uma versão descartável do bot ou do jogo com aquele conteúdo desligado, com pelo menos 200 runs e as mesmas seeds
- [ ] Sem nenhum valor fora, as notas ainda registram em que etapa a taxa de cada política mais mudou
- [ ] Travamento, run presa ou lentidão anormal achados na medição são corrigidos antes, e a linha de base é refeita. As correções ficam em commit separado, com teste
- [ ] Nada descartável fica no repositório

## Observações

- Rode em segundo plano. Na v8, três mil runs levaram uns 37 minutos com 6 threads. A v10 tem até 250 tropas e deve ser mais lenta.
- A linha de base sai uma vez só. Os tickets 02 e 03 comparam com ela, sem refazê-la.
- O mesmo conteúdo pode mudar a sequência do sorteio. Compare taxas, não seed a seed.
