# 19: Medição da etapa 1

**What to build:** os números da etapa são conferidos com o bot e com uma pessoa, e a etapa fecha dentro da tabela "Dificuldade" do GDD.

**Blocked by:** todos os outros: 03, 06, 08, 10, 11, 12, 13, 14, 15, 16, 17 e 18 (os demais vêm por eles)

**Bloqueio externo:** nenhum

**Área de código:** core (balanceamento), cards, docs

**Status:** ready-for-agent

- [ ] 1.000 runs por política no Brasão 0, com o relatório guardado na pasta da etapa e comparado por taxa com o relatório final da v9, não seed a seed
- [ ] Vitórias dentro da faixa: aleatória 1% a 5%, gulosa 38% a 48%, poupadora 25% a 35%. Em cada política, no máximo 10% das runs que venceram passam da rodada 50, e nenhuma chega à 100
- [ ] Fora da faixa, ajusta-se primeiro o conteúdo novo e só depois as Ondas. Cada ajuste e o motivo ficam anotados no ticket
- [ ] A tabela por Selo não mostra nenhum que ninguém joga nem um que decide a run sozinho; exceções anotadas
- [ ] A run da mesma seed e política se repete igual com todo o conteúdo ligado
- [ ] Um cenário no `Sim` junta no mesmo Espólio Juros, Dourada, Arrendada e Efêmera, e confere a ordem
- [ ] Capturas de `seals`, `demolish`, `troop-cap` e `board-marks` conferidas no caso mais cheio, com Selos, marcas e Lendárias
- [ ] A seção 12 do GDD não tem mais nada da etapa 1 além do que é de outras etapas, e o `GLOSSARY.md` e o `CLAUDE.md` estão em dia
- [ ] **Pessoa:** FPS da `horde`, com 250 tropas contra 250 inimigos, em release numa máquina com placa de vídeo. Se cair demais, o teto desce
- [ ] **Pessoa:** uma run cronometrada até a Vitória, com a duração anotada
