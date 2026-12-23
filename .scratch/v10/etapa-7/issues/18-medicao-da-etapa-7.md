# 18: Medição da etapa 7

**What to build:** saber se as cinco Fusões e as quatro Obras mantêm a dificuldade da v9 e se o ouro parado no Reinado caiu, com ajustes só no conteúdo desta etapa.

**Blocked by:** 03 a 17 (todos os tickets de conteúdo da etapa)

**Bloqueio externo:** etapa 6, 14 (Medição da etapa 6)

**Encaixe:** etapas 1, 2 e 3: medições fechadas, com o relatório salvo, para separar o que esta etapa mudou

**Área de código:** core (balanceamento), bot

**Status:** done

- [ ] Feito pelo agente: relatório das três políticas com 1.000 runs e Brasão 0, salvo na pasta da etapa antes de qualquer ajuste e de novo no fim
- [ ] Vitórias comparadas com o relatório final da v9, dentro da tabela "Dificuldade" do GDD: aleatória 1% a 5%, gulosa 38% a 48%, poupadora 25% a 35%
- [ ] Ouro guardado por dia no Reinado, em cada política, comparado com o da v9, com o número de runs que chegaram a cada dia; a gulosa não acumula milhares entre os dias 30 e 40 sem explicação nas notas
- [ ] Compras de cada Obra e chegada, jogada e vitória de cada Fusão nova registradas; as que o bot quase nunca monta são citadas como pouco medidas, porque ele não procura Plantas e não demole
- [ ] No máximo 10% das runs vencedoras passam do dia 50, e nenhuma chega ao 100; se passar, sobem primeiro os preços das Obras e depois as Ondas do Reinado, sem criar teto de valor (ADR 0002)
- [ ] Uma segunda faixa de seeds confere o resultado final
- [ ] Feito por uma pessoa: uma run cronometrada até a Vitória, entre 15 e 25 minutos, e alguns dias de Reinado comprando as Obras novas; tempo e impressões nas notas. Fica aberto e sinalizado até alguém jogar
- [ ] Feito por uma pessoa: a demo `horde` em release, numa máquina com placa de vídeo, com Renegados no Tabuleiro
- [ ] GDD: a etapa 7 consta como implementada e não resta regra dela na seção planejada; `CLAUDE.md` aponta os relatórios

## Notas

- Medido junto com a linha de base da v10, `.scratch/v10/baseline.txt` (1.000 runs por política, na etapa 9). A etapa 7 não teve medição própria nem ajuste de números. Quando este ticket foi fechado, a linha de base ainda não tinha sido entregue.
- Ficam abertos os critérios que dependem desses números e os que pedem uma pessoa. No último, a parte do GDD está pronta: a etapa consta como pronta e as regras saíram da seção planejada. Falta o `CLAUDE.md` apontar os relatórios, quando eles existirem.
