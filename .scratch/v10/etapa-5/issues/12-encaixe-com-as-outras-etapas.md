# 12: Embargo e Arca com Segundo amanhecer, Demolição e Audiência

**What to build:** conferir e acertar os pontos em que esta etapa encontra as anteriores. Atrasar o calendário não perde nem troca o Embargo, demolir não paga pelo nível da Arca, e a Arca espera a vez dela na fila completa.

**Blocked by:** 03 (Embargo anunciado, com Portões fechados), 05 (Flanco fechado e Torres mudas), 06 (Embargo Um de cada), 08 (Arca: níveis de graça depois do Decreto)

**Bloqueio externo:** etapa 1, 03 (Demolir Melhorias e Lendárias); etapa 1, 05 (Teto de 250 tropas com Força extra); etapa 1, 10 (Gêmea em construções e Melhorias); etapa 1, 14 (Fincada); etapa 3, 05 (Milícia e Clareira); etapa 3, 10 (Moenda); etapa 3, 12 (Segundo amanhecer); etapa 4, 05 (A Audiência abre, com o Mercador)

**Encaixe:** etapa 1: a Demolição com o registro de ouro pago por Lote, os Selos (Fincada e Gêmea) e o teto de tropas com Força extra; etapa 3: o atraso do calendário do Segundo amanhecer, a Milícia e a Moenda; etapa 4: a Audiência na fila de escolhas

**Área de código:** rounds (calendário, fila), board (Demolição, Esquadrões), cards

**Status:** done

- [x] O Segundo amanhecer jogado depois do anúncio leva o Embargo já sorteado para o novo dia da elite ou do Chefe, sem novo sorteio, e a prévia mostra o dia certo. Jogado antes, o anúncio também atrasa
- [x] O Gêmeo, que atrasa dois dias, segue a mesma regra
- [x] O nível da Arca não soma ao ouro pago no Lote: demolir depois devolve o mesmo que devolveria antes dela
- [x] Uma Fincada pode receber o nível da Arca, e nenhum Selo muda
- [x] Recusar o nível de uma construção de nível 1 mantém o bônus da Milícia
- [x] Portões fechados recusa as cartas de Demolição e as cartas de Facção, e deixa livre a Demolição pelo painel
- [x] A construção calada pelo Embargo não ocupa vaga no teto de tropas, e o corte do Um de cada se multiplica com a Força extra
- [x] Um Esquadrão calado não tem tropa para a Moenda sacrificar, e a Torre calada continua guardando o que já acumulou
- [x] No dia 6 com a escolha de Decreto, e num dia com Audiência, a ordem é Audiência, Traço permanente, Decreto, Arca, Aprimoramento, Especialização, Doutrina, e só até a Arca as outras ordens travam
- [x] Cenários no `Sim` para o atraso com Embargo anunciado, a Demolição depois da Arca e a Milícia protegida pela recusa
- [ ] GDD: a tabela "Calendário da run" vai para a seção definitiva nas linhas de Embargo e Arca _(vai no commit de documentos da etapa)_
