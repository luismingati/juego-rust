# 05: Febre do ouro

**What to build:** cada vez que o ouro ganho com abates soma um quinto do que a Onda paga sem bônus, as tropas atacam no dobro da cadência por 5 s, e os tempos se somam. O topo mostra quanto falta e quanto tempo resta.

**Blocked by:** 04 (Maré e o fator de cadência das tropas)

**Bloqueio externo:** nenhum

**Área de código:** economy, units, ui

**Status:** done

- [x] O valor de disparo é um quinto do ouro da Onda planejada sem bônus, contando Chefe e Força extra e sem contar Reforços, que não pagam. Fecha no começo da Batalha
- [x] Todo o ouro de abates conta para juntar, com os bônus de Decreto, Aprimoramento, Melhoria e Doutrina; renda, Juros e prêmios não contam
- [x] Um abate grande que passa do valor várias vezes dispara várias vezes, e o que sobra fica guardado para o próximo
- [x] Função pura da soma dos tempos: dois disparos seguidos dão 10 s, menos o que já passou
- [x] O dobro da cadência usa o fator do ticket 04 e vale só para tropas
- [x] Cenários no `Sim`: disparar acelera as tropas e depois volta ao normal; ouro com bônus dispara antes, sem mudar o valor; a Onda Miserável nunca dispara; a Batalha seguinte começa zerada
- [x] No Planejamento o topo mostra o valor do dia; na Batalha, quanto falta e os segundos restantes de cadência dobrada
- [x] Febre do ouro ligada no sorteio, com os números no `Balance`, e a linha dela no GDD definitivo

## Notas para quem implementa

- Decisão deste ticket: um quinto quebrado arredonda para cima, com mínimo de 1.

## Notas

- Um quinto do ouro da Onda arredonda para cima, com mínimo de 1.
- GDD e glossário fechados no fim da etapa. As frases do `CLAUDE.md` estão em `.scratch/v10/demos/`, e o coordenador as junta no fim da v10.
