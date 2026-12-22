# 02: Selos, Pactos e Presságios sem resposta certa

**What to build:** medir cada Presságio, Pacto e Selo sozinho e ajustar os números dos que são sempre bons ou sempre ruins. No fim, nenhum deles é a escolha óbvia nem a armadilha óbvia.

**Blocked by:** 01 (Linha de base da v10 e origem de cada desvio)

**Bloqueio externo:** etapa 4, 20 (Bot com Pacto forçado e relatório); etapa 6, 13 (Forçar um Presságio no bot)

**Encaixe:** etapas 4 e 6: opção do bot de forçar um Pacto e um Presságio, inclusive os que o Perfil ainda não liberou.

**Área de código:** `core` (balance), `cards`, `rounds`; o que a etapa de cada conteúdo criou.

**Status:** ready-for-agent

- [ ] 200 runs da gulosa, Brasão 0, seeds 1 a 200, com cada um dos 8 Presságios e dos 20 Pactos forçado
- [ ] A comparação é com as mesmas 200 seeds da gulosa sem nada forçado, medidas uma vez
- [ ] Para cada Pacto, as notas dizem em quantas das 200 runs ele foi mesmo aceito. Se foi em menos da metade, a diferença também é calculada só nessas runs, contra as mesmas seeds
- [ ] 200 runs da gulosa para cada um dos 5 Selos, com uma versão descartável em que todo Selo sorteado é aquele, quando cabe na carta. A chance de vir com Selo continua a normal
- [ ] Todo item com diferença acima de 15 pontos de vitória, para cima ou para baixo, é ajustado e medido de novo, até ficar dentro
- [ ] Os ajustes mexem primeiro em preço, chance e peso de sorteio, e só depois nos números do efeito. Regra, conteúdo antigo e Ondas não mudam
- [ ] Nenhum ajuste cria teto nas cartas que o ADR 0002 protege
- [ ] `.scratch/v10/forcados.txt` tem uma tabela com cada item: vitória, diferença, e valor antigo e novo do que mudou
- [ ] As notas avisam que o bot não enxerga a desvantagem de Olhos vendados; ele vai para o ticket 07
- [ ] Teste que fixava um número copiado do balanceamento passa a ler de lá
- [ ] As tabelas do GDD mostram os números novos
- [ ] `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando; nada descartável no repositório

## Observações

- São umas 6.800 runs da gulosa, fora as repetições. Rode em segundo plano e repita só o item ajustado.
- Com 200 runs, a margem de erro de cada taxa é de uns 7 pontos (95%). Diferença perto de 15 pede mais 200 seeds antes de mexer.
- As Provações ficam de fora: são difíceis de propósito e já foram medidas na etapa 8.
