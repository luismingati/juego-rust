# 12: Os Presságios junto com Selos, Terrenos, Espólio novo e Pactos

**What to build:** os Presságios respeitam o que as outras etapas trouxeram: nenhum Terreno que nunca virá, nenhum Pacto impossível e nenhuma informação escondida vazando na tela nova.

**Blocked by:** 06 (Sem volta e a Mão de 7 cartas); 07 (Reino pequeno); 08 (Primogênitos); 10 (Tempestade); 11 (Olhos vendados)

**Bloqueio externo:** etapa 1, 05 (Teto de 250 tropas com Força extra); etapa 1, 10 (Gêmea em construções e Melhorias); etapa 2, 05 (Plantas e Terrenos nos cantos do Lote); etapa 3, 04 (O conjunto da Facção na carta do Espólio); etapa 4, 05 (A Audiência abre, com o Mercador); etapa 4, 08 (Pactos de ouro: Agiota e expansão do Mestre de obras); etapa 4, 09 (Pactos de tropas e Poderes: Ferreiro e Desertor)

**Encaixe:** etapa 1: o Selo Gêmea dobrando o Esquadrão e o teto de tropas com Força extra; etapa 2: os Terrenos sorteados no começo da run e mostrados apagados fora da borda; etapa 3: a tela nova do Espólio e a carta de Facção como prêmio; etapa 4: a função que diz se cada Pacto cabe e os Pactos do Mercador (troca da Mão), do Mestre de obras (expansão grátis) e do Desertor (um uso a menos dos Poderes)

**Área de código:** rounds, board, ui

**Status:** done

- [x] Com Reino pequeno, os Terrenos da próxima expansão não aparecem fora da borda, e o botão ou a dica deles não fica na tela
- [x] Com Reino pequeno, o Pacto da expansão grátis não é oferecido; com Sem volta, o Pacto que encarece a troca da Mão também não. O visitante aparece só com o outro Pacto
- [x] Com Primogênitos, o Selo Gêmea e a Cidadela se multiplicam com o dobro ou a metade, e o que passa do teto vira Força extra
- [x] Com Tempestade e o Pacto que tira um uso, a recarga para no máximo já reduzido daquela Batalha
- [x] Com Olhos vendados, a tela nova do Espólio e a prévia depois de um Pacto que muda a Onda escondem composição, nomes dos Traços e do Chefe, e mostram a quantidade certa de Traços
- [x] Com Olhos vendados, o prêmio da opção dobra, e a carta de Facção não
- [x] No dia 1, o Presságio vem antes de qualquer outra escolha da fila
- [x] Um cenário no `Sim` por item, e a demo `blindfold` refeita na tela nova
- [x] GDD: as interações acima na forma definitiva

## Notas para quem implementa

- Se só uma das etapas externas estiver pronta, dá para fazer os itens dela e deixar os outros abertos.

## Notas

- Com Sem volta, o Pacto recusado é a Venda apressada: sem troca da Mão, o preço dele não custaria nada.
- Com Olhos vendados, os Pactos que sorteiam Traços mostram no preço só quantos vêm. A Égide profana e o Presságio duradouro continuam citando o Traço, porque um é sempre o mesmo e o outro é escolhido pelo jogador.
- Com Olhos vendados, a carta de Facção não ocupa o espaço de nenhuma das duas Raras prometidas.
- Os Terrenos apagados fora da borda, a dica deles e a prévia da carta Expandir saem da mesma função (`coming_terrains`), que não devolve nada com Reino pequeno.
- Com Olhos vendados, o Embargo anunciado e os Traços permanentes continuam à vista: o Presságio só esconde o que foi sorteado para a Onda.
- GDD e glossário fechados no fim da etapa. As frases do `CLAUDE.md` estão em `.scratch/v10/demos/`, e o coordenador as junta no fim da v10.
