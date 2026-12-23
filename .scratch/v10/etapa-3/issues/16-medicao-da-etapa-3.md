# 16: Medição da etapa 3

**What to build:** saber se as cartas de Facção mudaram a dificuldade, o desempenho ou a duração da run, e ajustar os números que saíram da meta.

**Blocked by:** todos os outros tickets desta etapa (01 a 15)

**Bloqueio externo:** etapa 1, 05 (Teto de 250 tropas com Força extra); etapa 2, 15 (Medição da etapa 2)

**Encaixe:** etapa 1: o teto de 250 tropas com Força extra, para medir a `horde` no tamanho final. Etapa 2: o relatório de medição dela, como ponto de comparação

**Área de código:** core (`Balance`), bot, debug

**Status:** done

- [x] **Agente:** 1.000 runs por política no Brasão 0, com o relatório guardado junto dos arquivos da etapa
- [x] **Agente:** a vitória fica dentro da tabela "Dificuldade" do GDD: aleatória de 1% a 5%, gulosa de 38% a 48%, poupadora de 25% a 35%; o fim do Reinado também. Fora da meta, só números do `Balance` mudam, e a medição é refeita
- [x] **Agente:** a chance medida bate com 1 em 4, 1 em 2 e certeza. As cartas com oferta baixa demais ou vitória muito fora da média são listadas nas notas, com o ajuste ou o motivo de não ajustar
- [x] **Agente:** a demo `horde` roda em release offscreen com 250 tropas, 50 convertidos e 250 inimigos, e o FPS fica nas notas com a máquina usada. O cenário mais pesado também cobre a Vira-casaca com várias cópias
- [x] **Agente:** todas as demos da etapa são capturadas e conferidas: `spoils`, `spoils-drawer`, `faction-cards`, `wide-spoils`, `turncoats` e `royal-copy`
- [ ] **Pessoa:** mede a `horde` em release numa máquina com placa de vídeo. Se o FPS cair demais, o teto desce, como diz o GDD
- [ ] **Pessoa:** joga uma run cronometrada até a Vitória, de 15 a 25 minutos, e anota quanto tempo passa no Espólio e se deu para distinguir os convertidos de relance
- [x] GDD e glossário não têm mais nada da etapa 3 como planejado, e os números finais batem com o `Balance`

## Notas

- Medição parcial por falta de CPU: 40 runs por política no Brasão 0, seeds 1 a 40, em `.scratch/v10/etapa-3/medicao-40.txt`. Inclui o que as outras etapas já tinham entregue (Embargo, Arca, Obras do Reinado, Audiência). As 1.000 runs e qualquer ajuste ficam para a medição final da v10.

| Política | v9 (1.000 runs) | Etapa 2 (40 runs) | Agora (40 runs) | Faixa |
|---|---|---|---|---|
| Aleatória | 3,2% | 5,0% | 7,5% | 1% a 5% |
| Gulosa | 42,8% | 47,5% | 57,5% | 38% a 48% |
| Poupadora | 29,8% | 17,5% | 45,0% | 25% a 35% |

- **As três políticas ficaram acima da faixa.** Com 40 runs a margem é de cerca de 15 pontos na gulosa e na poupadora, então cada número sozinho pode ser acaso. As três subirem juntas sugere um jogo mais fácil. Esta medição não separa o efeito das cartas de Facção do efeito da Arca e do resto que entrou desde a etapa 2.
- **Reinado longo**: 3 das 18 vitórias da poupadora passaram da rodada 50 (16,7%, e o limite é 10%). A maior foi até a 62. Nenhuma run travou nem chegou à 100.
- Nada foi ajustado com amostra tão pequena. Para a medição final: olhar primeiro a dificuldade geral, e comparar as mesmas seeds com a chance da carta de Facção zerada no `Balance`.
- **Chance da carta**, na gulosa: 54 de 216 (25%) sem Traço, 119 de 226 (53%) com um e 138 de 138 com dois.
- O relatório guardado conta como vencida a Onda em que o castelo caiu no meio da Batalha, por isso a Amarela aparece nele com 40/44 e 42/47. O bot foi corrigido, e a gulosa, repetida com as mesmas seeds, deu 40/40 e as mesmas 23 vitórias.
- **Ofertas baixas**: Segundo amanhecer (12 na gulosa e 16 na poupadora) e Moenda (16 e 13), as duas da Roxa, que tem quatro cartas e regras de uso mais estreitas. A Milícia também sai pouco (20 e 12), porque pede uma construção de tropa no nível 1. Não ajustado: é efeito das regras da spec.
- A vitória das runs que compraram uma carta de Facção fica entre 59% e 100%, contra 57,5% e 45% de média. Isso não prova que a carta decide a run: quem dura mais recebe e compra mais cartas.
- Determinismo: 6 runs por política com 1 e com 2 linhas de execução deram relatórios idênticos.
- Capturas conferidas: `spoils`, `spoils-drawer`, `faction-cards`, `wide-spoils`, `turncoats`, `royal-copy`, `second-dawn` e `horde`. Elas mostraram cartas cortadas no `wide-spoils`, a marca do convertido em cima da unidade errada, um símbolo que a fonte não tem e a arte errada da Clareira, tudo corrigido.
- FPS da `horde` em release: não medido. O offscreen daqui, no perfil de desenvolvimento, com renderização por software e a máquina ocupada, deu 0,9 de média e não serve de referência.
### Medição final da v10 (etapa 9)

Tudo junto, 1.000 runs por política no Brasão 0, seeds 1 a 1000, em `.scratch/v10/relatorio-final.txt`. Os ajustes, um por linha, estão no ticket 03 da etapa 9.

| Política | v9 | Linha de base | Final | Faixa | Vencedoras além do dia 50 |
|---|---|---|---|---|---|
| Aleatória | 3,2% | 20,0% | 4,8% | 1% a 5% | 0 |
| Gulosa | 42,8% | 58,2% | 42,6% | 38% a 48% | 1,6% |
| Poupadora | 29,8% | 37,8% | 25,2% | 25% a 35% | 5,2% |

- Nenhuma run travou nem chegou ao dia 100.
- **Cartas de Facção**: sem elas a gulosa vence 60,8% contra 56,5% (400 runs, linha de base), diferença dentro da margem. Elas não facilitam chegar ao primeiro Chefe.
- **O Reinado longo vinha delas**: na poupadora da linha de base, 15,1% das vencedoras passavam do dia 50, e só 3,5% sem as cartas. Cortar a chance pela metade ou dobrar o preço das raras não resolveu, então as Ondas do Reinado cresceram, sem teto em carta nenhuma.
- A chance e o preço das cartas de Facção não mudaram.
- **FPS da `horde` em release**, fora da janela, em 1280×720: 11,5 de média em 16,5 s de luta (189 quadros, pior quadro de 114 ms), com 250 tropas, 50 convertidos e 250 inimigos. A máquina é um servidor de 4 núcleos (Xeon 2,1 GHz) sem placa de vídeo, que desenha tudo por software. O número mostra que a cena roda até o fim, mas não serve para decidir o teto: isso continua com a pessoa, no ticket 05 da etapa 9. As 50 vagas de convertidos cheias são o mesmo que várias cópias da Vira-casaca dariam.
