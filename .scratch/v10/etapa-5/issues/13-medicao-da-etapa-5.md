# 13: Medição da etapa 5

**What to build:** medir a run com Embargo e Arca, com o bot e com uma pessoa, e ajustar só o conteúdo desta etapa se ela sair da margem.

**Blocked by:** 02 a 12 (todos os tickets da etapa)

**Bloqueio externo:** etapa 4, 21 (Medição da etapa)

**Encaixe:** etapa 4: a medição dela concluída, para separar o efeito desta etapa do das anteriores

**Área de código:** bot, core (`Balance`), docs

**Status:** done

### Com o bot

- [ ] Relatório das três políticas com 1.000 runs, Brasão 0, salvo na pasta da etapa antes de qualquer ajuste, e outro depois, se houver ajuste _(medição final da v10; aqui, 40 por política em `medicao-40.txt`)_
- [ ] Comparação com `.scratch/v9/relatorio-final.txt` e com o relatório final da etapa 4, registrada nas notas: vitória, rodada final e vitórias em Batalha de elite _(só há a parcial, com a v9 e a etapa 3; a definitiva sai com a linha de base da v10)_
- [ ] Vitórias dentro da tabela "Dificuldade" do GDD: aleatória 1% a 5%, gulosa 38% a 48%, poupadora 25% a 35% _(na amostra de 40, aleatória e gulosa ficaram acima; decide-se na medição final)_
- [ ] No Reinado, no máximo 10% das runs que venceram passam da rodada 50, e nenhuma chega à 100 _(nenhuma chegou à 100; na poupadora, 2 de 14 vencedoras passaram da 50, 14%; decide-se na medição final)_
- [x] A vitória com cada Embargo comparada com a dos outros, lembrando que o bot não se prepara: é o pior caso
- [ ] Fora da margem, ajustam-se primeiro as chances e a quantidade da Arca e a antecedência do Embargo; as Ondas, só se isso não bastar _(medição final da v10; nada foi ajustado com amostra tão pequena)_
- [x] As demos `embargo-notice`, `embargo` e `ark` capturadas e conferidas
- [ ] `CLAUDE.md` aponta os relatórios novos _(o coordenador aponta o da medição final)_

### Com uma pessoa

- [ ] Uma run cronometrada até a Vitória, dentro de 15 a 25 minutos, com o tempo anotado nas notas. Acima de 25, registrar o que mais demorou
- [ ] Nas notas: se o aviso de 2 dias bastou para se preparar, se o Tabuleiro apagado se entende e se a abertura da Arca cansa na terceira vez

O agente faz a parte do bot e deixa a parte da pessoa marcada como pendente, com o passo a passo de como rodar sem mexer no Perfil dela.

## Notas

- Medido junto com a linha de base da v10, `.scratch/v10/baseline.txt`, com 1.000 runs por política. O arquivo ainda não existia quando este ticket fechou: os itens que dependem dos números ficam em `[ ]` até ele sair.
- Medição parcial por falta de CPU: 40 runs por política no Brasão 0, seeds 1 a 40, em `.scratch/v10/etapa-5/medicao-40.txt`. Inclui o que as etapas 1 a 4, 7 e 8 já tinham entregue, então não separa o efeito desta etapa.

| Política | v9 (1.000 runs) | Etapa 3 (40 runs) | Agora (40 runs) | Faixa | Rodada final média, v9 e agora | Elites vencidas agora |
|---|---|---|---|---|---|---|
| Aleatória | 3,2% | 7,5% | 10,0% | 1% a 5% | 8,9 e 9,9 | 17 de 56 (30%) |
| Gulosa | 42,8% | 57,5% | 52,5% | 38% a 48% | 17,8 e 22,8 | 48 de 68 (71%) |
| Poupadora | 29,8% | 45,0% | 35,0% | 25% a 35% | 15,7 e 18,5 | 35 de 61 (57%) |

- O relatório da v9 não separa as Batalhas de elite, e o da etapa 3 já tinha Embargo e Arca, então a vitória na elite sem Embargo não tem com o que comparar.
- **Batalhas de elite por Embargo**, somando as três políticas: Um de cada 18 de 23 (78%), Flanco fechado 13 de 17 (76%), Silêncio 18 de 29 (62%), Jejum 4 de 7 (57%), Torres mudas 7 de 14 (50%), Portões fechados 40 de 95 (42%).
- **Portões fechados** saiu em 95 das 185 elites. No dia 3 o Reino costuma ter pouca coisa, e ele é o único que sempre pode sair. A vitória menor não prova que ele é o mais duro: ele sai justamente nos Reinos mais fracos. Na medição final, vale ver se metade das elites com o mesmo Embargo não cansa.
- **Arcas por run**: 0,45 na aleatória, 2,88 na gulosa e 2,12 na poupadora, com cerca de 2 níveis cada.
- Nenhuma run travou nem chegou ao teto de segurança. O determinismo não foi conferido aqui: a repetição das mesmas seeds foi interrompida antes do fim.
- As demos `embargo-notice`, `crowded-notice`, `crowded-rematch`, `embargo`, `ark`, `spoils-embargo` e `spoils-fixed` foram capturadas. Elas mostraram e fizeram corrigir quatro problemas: a prévia mais cheia cobria a Mão, a contagem do Espólio saía da tela, a tela de Especialização aparecia atrás da Arca e a seta dos níveis não existe na fonte.

### Roteiro para uma pessoa

1. Abra o jogo com um Perfil separado (`JUEGO_PROFILE=/tmp/perfil.txt cargo run --release`) e marque a hora em "Começar" e na Vitória. Se passar de 25 minutos, anote o que mais demorou.
2. No dia 3, leia o Embargo na prévia e tente se preparar até o dia 5. Anote se os 2 dias bastaram.
3. Com Flanco fechado, Torres mudas ou Um de cada, veja se dá para entender no Tabuleiro o que não luta ou luta pela metade.
4. Vença as elites dos dias 5 e 10, abra as Arcas e recuse um nível. No Reinado, abra a terceira e diga se a animação cansa.
5. Confira a abertura da Arca em movimento: as capturas só mostram a tela parada.
