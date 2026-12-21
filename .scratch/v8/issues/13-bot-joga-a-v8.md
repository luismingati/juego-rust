# 13: Bot joga a v8

**What to build:** o bot troca a Mão, compra níveis e Obras, faz as escolhas do Chefe e continua reinando, e o relatório mostra até onde cada política chega.

**Blocked by:** 05 (Chefes: Conquistador e Guardião), 07 (Traço permanente e Decreto do Chefe), 10 (Obras: Segunda Reserva e Corte ampliada), 11 (Exaustão) e o ticket 12 da v7 (Gulosa tropas primeiro)

**Status:** ready-for-agent

- [ ] Sem carta que caiba, a gulosa compra, nessa ordem: nível da construção de tropa mais forte, Muralhas com o castelo abaixo da metade, Torreão, Obras únicas e troca de Mão; a poupadora faz o mesmo com o que passa do teto de Juros
- [ ] A aleatória inclui níveis e Obras nas jogadas válidas
- [ ] O bot usa os dois espaços da Reserva e escolhe o Traço permanente ao acaso
- [ ] Todas continuam reinando depois da Vitória, com um teto de rodadas de segurança
- [ ] O relatório separa vitória de rodada final e mostra média, mediana e maior dia, ouro parado no Reinado, quedas por Chefe e Batalhas que chegaram à Exaustão
- [ ] A mesma seed com a mesma política continua dando a mesma run
- [ ] Linha de base de mil runs por política salva na pasta da v8; `CLAUDE.md` atualizado
