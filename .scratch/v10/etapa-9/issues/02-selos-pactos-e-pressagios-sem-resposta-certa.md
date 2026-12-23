# 02: Selos, Pactos e Presságios sem resposta certa

**What to build:** medir cada Presságio, Pacto e Selo sozinho e ajustar os números dos que são sempre bons ou sempre ruins. No fim, nenhum deles é a escolha óbvia nem a armadilha óbvia.

**Blocked by:** 01 (Linha de base da v10 e origem de cada desvio)

**Bloqueio externo:** etapa 4, 20 (Bot com Pacto forçado e relatório); etapa 6, 13 (Forçar um Presságio no bot)

**Encaixe:** etapas 4 e 6: opção do bot de forçar um Pacto e um Presságio, inclusive os que o Perfil ainda não liberou.

**Área de código:** `core` (balance), `cards`, `rounds`; o que a etapa de cada conteúdo criou.

**Status:** done

- [x] 200 runs da gulosa, Brasão 0, seeds 1 a 200, com cada um dos 8 Presságios e dos 20 Pactos forçado
- [x] A comparação é com as mesmas 200 seeds da gulosa sem nada forçado, medidas uma vez
- [x] Para cada Pacto, as notas dizem em quantas das 200 runs ele foi mesmo aceito. Se foi em menos da metade, a diferença também é calculada só nessas runs, contra as mesmas seeds
- [x] 200 runs da gulosa para cada um dos 5 Selos, com uma versão descartável em que todo Selo sorteado é aquele, quando cabe na carta. A chance de vir com Selo continua a normal
- [ ] Todo item com diferença acima de 15 pontos de vitória, para cima ou para baixo, é ajustado e medido de novo, até ficar dentro
- [x] Os ajustes mexem primeiro em preço, chance e peso de sorteio, e só depois nos números do efeito. Regra, conteúdo antigo e Ondas não mudam
- [x] Nenhum ajuste cria teto nas cartas que o ADR 0002 protege
- [x] `.scratch/v10/forcados.txt` tem uma tabela com cada item: vitória, diferença, e valor antigo e novo do que mudou
- [x] As notas avisam que o bot não enxerga a desvantagem de Olhos vendados; ele vai para o ticket 07
- [x] Teste que fixava um número copiado do balanceamento passa a ler de lá
- [x] As tabelas do GDD mostram os números novos
- [x] `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando; nada descartável no repositório

## Observações

- São umas 6.800 runs da gulosa, fora as repetições. Rode em segundo plano e repita só o item ajustado.
- Com 200 runs, a margem de erro de cada taxa é de uns 7 pontos (95%). Diferença perto de 15 pede mais 200 seeds antes de mexer.
- As Provações ficam de fora: são difíceis de propósito e já foram medidas na etapa 8.

## Notas

- **Resultado**: `.scratch/v10/forcados.txt` tem a tabela inteira, já com os números finais. Dos 33 itens, 32 ficam dentro dos 15 pontos.
- **Fica em `[ ]`: Sem volta**, que passou do limite por pouco: +15,6 pontos em 1.000 seeds (58,2% contra 42,6%), +17,0 nas primeiras 400. O único número dele é a carta a mais por Mão, e menos que uma não existe. Sem a carta, o Presságio dá 39,8% em 400 seeds, igual à run comum: é ela que decide. Baixar mais pede regra nova, então a decisão fica para quem jogar os tickets 05 e 07.
- **Medição rápida**: cada run forçada parou na Vitória, porque a meta é sobre a taxa de vitória. Isso deixou tudo abaixo de 4 h, sem precisar da triagem de 100 runs. A versão do bot que para na Vitória e a que força o Selo são descartáveis e não estão no repositório.
- **Pactos aceitos**: a maioria nas 200 runs; os menores são Marca na bigorna (102), Reflexo (160), Pedra por pedra (180) e Vigília (181). Nenhum abaixo da metade. A tabela traz mesmo assim a diferença só nas runs em que o Pacto aconteceu.

| Mudou | Antes | Agora | Diferença antes | Diferença agora |
|---|---|---|---|---|
| Empréstimo | recebe 150 | recebe 100 | +24,5 | +14,5 |
| Carga rara | paga 60 | paga 40 | −17,5 | −11,8 |
| Primogênitos | ×2 e ÷2 | ×1,2 e ÷4 | +33,0 | +9,2 |
| Febre do ouro | a cada 20% do ouro, +100% de cadência | a cada 30%, +50% | +20,0 | +9,0 |
| Maré | +50% e −25% | +30% e −30% | +9,0 | +6,5 |
| Reino pequeno | nível a 50% do preço | a 60% | +8,5 | +8,0 |

- Maré e Reino pequeno já estavam dentro. Baixaram pelo ticket 03: a aleatória aceita três em cada quatro Presságios e passava da faixa por causa deles.
- Primogênitos aceitava só número inteiro no multiplicador; agora aceita fração, e a Ficha, a carta e a marca no Tabuleiro mostram "×1,2".
- Escritura (−12,8), Venda rápida (+12,2) e Traço duradouro (−11,5) são os outros mais distantes. Em todos os Pactos de ouro, o que pesa é receber ou perder ouro no dia 3.
- **Olhos vendados**: o bot não olha a Onda para decidir, então só mede o prêmio em dobro. O custo de não ver fica para o ticket 07.
- **Vidente**: o bot não constrói pensando no Lote marcado, então o ganho de uma pessoa é maior que o medido.
