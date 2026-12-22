# 08: Vira-casaca e os convertidos

**What to build:** um Decreto da Vermelha: a cada 10 abates de um Esquadrão, o último inimigo morto volta lutando do lado do jogador até cair ou a Batalha acabar.

**Blocked by:** 01 (Entrega da carta de Facção, com a Pensão)

**Bloqueio externo:** nenhum

**Encaixe:** As 50 vagas são separadas do teto de tropas, então valem com 80 ou com 250.

**Área de código:** units, cards, rounds, debug, ui

**Status:** done

- [x] Rara, 60, Arquétipo de Abate. Com várias cópias, converte a cada 10 abates divididos pelas cópias, arredondando para cima
- [x] A conversão vem depois do abate, no ponto único que credita os abates. O abate vale normal, com ouro e reações. A contagem é por Esquadrão e zera a cada Batalha; abates de Torre, castelo e Poder não contam
- [x] O Chefe nunca é convertido. Se o abate da vez é o Chefe, a conversão daquela vez se perde. Reforços do Profeta podem ser convertidos
- [x] O convertido nasce onde o inimigo caiu, com metade da vida máxima, o mesmo dano e a Força extra da Onda, sem Traços nem Papel, e luta como tropa comum
- [x] Os abates e o dano dele são do Lote que o converteu e contam para a próxima conversão. A morte dele conta como a de uma tropa no Pacto de sangue, na Morte explosiva e na Pensão
- [x] Não recebe Melhorias nem bônus da construção, não volta pelo Cemitério nem pela Legião, não vira Vanguarda e não entra na Mesma lâmina quando ela existir
- [x] Tem 50 vagas próprias, fora do teto de tropas e sem gastar o lugar delas; com 50 vivos, a conversão seguinte se perde. O número fica no `Balance`
- [x] Um convertido vivo mantém a Batalha. Se a última tropa cai no mesmo instante em que nasce um convertido, a Batalha continua. No fim da Batalha ele some
- [x] O convertido usa a cor azul do jogador e tem uma marca própria, para não ser confundido com um inimigo nem com uma tropa comum. Há um efeito curto na conversão
- [x] Demo `turncoats` com convertidos em plena Batalha; a demo `horde` ganha 50 convertidos e o FPS offscreen é registrado no ticket
- [x] Cenários no `Sim`: o décimo inimigo volta como aliado; o Chefe, não; com 50 vivos, a conversão se perde; os abates do convertido contam para o Esquadrão; ele não herda os Traços; a Batalha não acaba com só ele vivo
- [x] GDD: a carta e as vagas vão para as seções definitivas. Glossário: entra o termo "Convertido". `CLAUDE.md` lista a demo

## Notas

- O dano e os abates do convertido vão para o Lote que o converteu, no relatório e na próxima conversão. O golpe dele não conta para o Décimo golpe nem usa a Mesma lâmina.
- Abates em dobro (Troféus) contam em dobro para a conversão.
- A marca é um losango vermelho no peito. Acima da cabeça ele caía sobre a unidade de trás.
- FPS da `horde` offscreen, com 250 tropas, 50 convertidos e 250 inimigos: 0,9 de média. Foi medido no perfil de desenvolvimento, com renderização por software e a máquina ocupada, então não diz nada sobre o jogo real. O FPS em release fica com o 16.
- GDD e glossário foram escritos no lote de documentos da etapa.
