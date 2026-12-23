# 19: Medição da etapa 1

**What to build:** os números da etapa são conferidos com o bot e com uma pessoa, e a etapa fecha dentro da tabela "Dificuldade" do GDD.

**Blocked by:** todos os outros: 03, 06, 08, 10, 11, 12, 13, 14, 15, 16, 17 e 18 (os demais vêm por eles)

**Bloqueio externo:** nenhum

**Área de código:** core (balanceamento), cards, docs

**Status:** done

- [x] 1.000 runs por política no Brasão 0, com o relatório guardado na pasta da etapa e comparado por taxa com o relatório final da v9, não seed a seed
- [x] Vitórias dentro da faixa: aleatória 1% a 5%, gulosa 38% a 48%, poupadora 25% a 35%. Em cada política, no máximo 10% das runs que venceram passam da rodada 50, e nenhuma chega à 100
- [x] Fora da faixa, ajusta-se primeiro o conteúdo novo e só depois as Ondas. Cada ajuste e o motivo ficam anotados no ticket
- [x] A tabela por Selo não mostra nenhum que ninguém joga nem um que decide a run sozinho; exceções anotadas
- [x] A run da mesma seed e política se repete igual com todo o conteúdo ligado
- [x] Um cenário no `Sim` junta no mesmo Espólio Juros, Dourada, Arrendada e Efêmera, e confere a ordem
- [x] Capturas de `seals`, `demolish`, `troop-cap` e `board-marks` conferidas no caso mais cheio, com Selos, marcas e Lendárias
- [x] A seção 12 do GDD não tem mais nada da etapa 1 além do que é de outras etapas, e o `GLOSSARY.md` e o `CLAUDE.md` estão em dia
- [ ] **Pessoa:** FPS da `horde`, com 250 tropas contra 250 inimigos, em release numa máquina com placa de vídeo. Se cair demais, o teto desce
- [ ] **Pessoa:** uma run cronometrada até a Vitória, com a duração anotada

## Notas

- Medição parcial por falta de CPU: 40 runs por política no Brasão 0, em `.scratch/v10/etapa-1/medicao-40.txt`. Ela já inclui o que as outras etapas tinham entregue até ali (Plantas, Terrenos, Audiência, Obras do Reinado). As 1.000 runs, com qualquer ajuste, ficam para a medição final da v10.

| Política | v9 (1.000 runs) | Agora (40 runs) | Faixa |
|---|---|---|---|
| Aleatória | 3,2% | 2,5% | 1% a 5% |
| Gulosa | 42,8% | 47,5% | 38% a 48% |
| Poupadora | 29,8% | 17,5% | 25% a 35% |

- A poupadora ficou abaixo da faixa. Com 40 runs a margem é de cerca de 12 pontos para cada lado, então a diferença pode ser acaso, mas é o primeiro número a olhar na medição final. Nada foi ajustado com amostra tão pequena.
- Nenhuma run passou da rodada 50 nem chegou à 100.
- Todos os Selos são jogados pela gulosa e pela poupadora. A amostra da Fincada (10 e 8 ofertas) é pequena demais para dizer se decide a run.
- O `GLOSSARY.md` está em dia. As frases das demos para o `CLAUDE.md` estão em `.scratch/v10/demos/`.
- Pendente de uma pessoa: o FPS da `horde` em release e a run cronometrada.
### Medição final da v10 (etapa 9)

Tudo junto, 1.000 runs por política no Brasão 0, seeds 1 a 1000, em `.scratch/v10/relatorio-final.txt`. Os ajustes, um por linha, estão no ticket 03 da etapa 9.

| Política | v9 | Linha de base | Final | Faixa | Vencedoras além do dia 50 |
|---|---|---|---|---|---|
| Aleatória | 3,2% | 20,0% | 4,8% | 1% a 5% | 0 |
| Gulosa | 42,8% | 58,2% | 42,6% | 38% a 48% | 1,6% |
| Poupadora | 29,8% | 37,8% | 25,2% | 25% a 35% | 5,2% |

- Nenhuma run travou nem chegou ao dia 100.
- **Selos**: na gulosa, todos são jogados, de 61,5% (Fincada) a 80,3% (Gêmea) das ofertas. Forçando um Selo por vez, a vitória muda de −6,5 (Efêmera) a +5,0 pontos (Gêmea), então nenhum decide a run. Nenhum número de Selo mudou.
- Continuam abertos os dois itens de pessoa, nos tickets 05 e 06 da etapa 9.
