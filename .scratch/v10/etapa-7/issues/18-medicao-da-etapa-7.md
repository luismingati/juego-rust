# 18: Medição da etapa 7

**What to build:** saber se as cinco Fusões e as quatro Obras mantêm a dificuldade da v9 e se o ouro parado no Reinado caiu, com ajustes só no conteúdo desta etapa.

**Blocked by:** 03 a 17 (todos os tickets de conteúdo da etapa)

**Bloqueio externo:** etapa 6, 14 (Medição da etapa 6)

**Encaixe:** etapas 1, 2 e 3: medições fechadas, com o relatório salvo, para separar o que esta etapa mudou

**Área de código:** core (balanceamento), bot

**Status:** done

- [x] Feito pelo agente: relatório das três políticas com 1.000 runs e Brasão 0, salvo na pasta da etapa antes de qualquer ajuste e de novo no fim
- [x] Vitórias comparadas com o relatório final da v9, dentro da tabela "Dificuldade" do GDD: aleatória 1% a 5%, gulosa 38% a 48%, poupadora 25% a 35%
- [x] Ouro guardado por dia no Reinado, em cada política, comparado com o da v9, com o número de runs que chegaram a cada dia; a gulosa não acumula milhares entre os dias 30 e 40 sem explicação nas notas
- [x] Compras de cada Obra e chegada, jogada e vitória de cada Fusão nova registradas; as que o bot quase nunca monta são citadas como pouco medidas, porque ele não procura Plantas e não demole
- [x] No máximo 10% das runs vencedoras passam do dia 50, e nenhuma chega ao 100; se passar, sobem primeiro os preços das Obras e depois as Ondas do Reinado, sem criar teto de valor (ADR 0002)
- [x] Uma segunda faixa de seeds confere o resultado final
- [ ] Feito por uma pessoa: uma run cronometrada até a Vitória, entre 15 e 25 minutos, e alguns dias de Reinado comprando as Obras novas; tempo e impressões nas notas. Fica aberto e sinalizado até alguém jogar
- [ ] Feito por uma pessoa: a demo `horde` em release, numa máquina com placa de vídeo, com Renegados no Tabuleiro
- [x] GDD: a etapa 7 consta como implementada e não resta regra dela na seção planejada; `CLAUDE.md` aponta os relatórios

## Notas

- Medido junto com a linha de base da v10, `.scratch/v10/baseline.txt` (1.000 runs por política, na etapa 9). A etapa 7 não teve medição própria nem ajuste de números. Quando este ticket foi fechado, a linha de base ainda não tinha sido entregue.
- Ficam abertos os critérios que dependem desses números e os que pedem uma pessoa. No último, a parte do GDD está pronta: a etapa consta como pronta e as regras saíram da seção planejada. Falta o `CLAUDE.md` apontar os relatórios, quando eles existirem.
### Medição final da v10 (etapa 9)

Tudo junto, 1.000 runs por política no Brasão 0, seeds 1 a 1000, em `.scratch/v10/relatorio-final.txt`. Os ajustes, um por linha, estão no ticket 03 da etapa 9.

| Política | v9 | Linha de base | Final | Faixa | Vencedoras além do dia 50 |
|---|---|---|---|---|---|
| Aleatória | 3,2% | 20,0% | 4,8% | 1% a 5% | 0 |
| Gulosa | 42,8% | 58,2% | 42,6% | 38% a 48% | 1,6% |
| Poupadora | 29,8% | 37,8% | 25,2% | 25% a 35% | 5,2% |

- Nenhuma run travou nem chegou ao dia 100.
- **Outra faixa de seeds** (gulosa, 1001 a 2000): 43,6% de vitória, 9 das 436 vencedoras (2,1%) além do dia 50, maior rodada 93.
- **Ouro guardado ao Batalhar no Reinado**, com o número de runs que chegaram ao dia:

| Política | Versão | Dia 20 | Dia 30 | Dia 35 | Dia 40 | Dia 50 |
|---|---|---|---|---|---|---|
| Gulosa | v9 | 8 (395 runs) | 35 (148) | 1.747 (70) | 13.923 (46) | 148.026 (15) |
| Gulosa | v10 | 12 (400) | 15 (185) | 14 (78) | 221 (37) | 40.887 (8) |
| Poupadora | v9 | 332 (279) | 654 (174) | 1.519 (100) | 11.429 (61) | 94.624 (18) |
| Poupadora | v10 | 327 (245) | 534 (175) | 759 (104) | 1.117 (60) | 18.396 (15) |
| Aleatória | v9 | 308 (14) | 59 (1) | — | — | — |
| Aleatória | v10 | 297 (35) | 109 (4) | 14.131 (1) | — | — |

- A gulosa não acumula mais milhares entre os dias 30 e 40: as Obras de segundo grau gastam o que sobrava. Depois do dia 45 o ouro ainda dispara, em poucas runs.
- **Obras de segundo grau**, compras na gulosa: Ameias 526 (131 runs), Armaria 908 (208), Casa dos selos 42 (35), Chancelaria 548 (139). Os preços não mudaram: tirar Ameias e Armaria não encurtou o Reinado (19,2% das vencedoras além do dia 50, contra 15,1%).
- **Fusões novas**, chegou à Mão, foi jogada e vitória, na gulosa: Renegados 409, 365 e 89,6%; Torre do ermo 173, 147 e 100%; Engenho de ossos 120, 111 e 96,4%; Forja das ruínas 312, 291 e 89,0%; Irmandade de armas 2, 2 e 100%. A vitória alta também vem de só chegar nelas quem já vai bem.
- **Pouco medidos**: Irmandade de armas, que pede uma Fileira, e tudo o que depende de Planta ou de Demolição, porque o bot não procura Plantas nem demole.
