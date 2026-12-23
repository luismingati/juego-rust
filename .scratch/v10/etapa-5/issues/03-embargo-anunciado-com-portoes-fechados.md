# 03: Embargo anunciado, com Portões fechados

**What to build:** o caminho inteiro do Embargo, com o primeiro deles valendo. As elites dos dias 5 e 10 e os Chefes do Reinado ganham uma proibição para aquele dia, anunciada antes na prévia da Onda. Em Portões fechados, nenhuma carta pode ser jogada naquele dia. O Embargo toma o lugar do Traço sorteado da elite.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** rounds (calendário, Traços, estado da run), cards (Mão e Reserva), ui (prévia da Onda, Mão), bot, debug

**Status:** done

### Anúncio

- [x] O Embargo da elite é sorteado no Planejamento de 2 dias antes (dias 3 e 8). O do Chefe do Reinado, no Planejamento em que o Chefe é anunciado
- [x] O dia vem do calendário da run, não de números fixos no código do Embargo; a antecedência da elite fica no `Balance`
- [x] O Embargo sorteado fica guardado até o fim da Batalha dele e não muda se o Tabuleiro mudar depois
- [x] O primeiro Chefe e toda revanche não têm Embargo
- [x] A elite deixa de ter Traço sorteado; os Traços permanentes do Reinado continuam junto do Embargo no Chefe
- [x] Os seis Embargos existem com nome e regra, mas só entram no sorteio os que já têm efeito. Neste ticket, só Portões fechados. Os tickets 04 a 07 ligam os outros
- [x] Uma função pura diz quais Embargos ligados atingem o jogador no estado atual, e outra sorteia sem repetir até todos os possíveis terem saído. Portões fechados sempre é possível
- [x] "Todos os possíveis" se refere aos que atingem o jogador naquele dia: se todos esses já saíram, eles voltam a valer
- [x] A run nova começa sem Embargo e sem registro dos que saíram

### Prévia

- [x] Do anúncio até o dia, a prévia da Onda mostra o Embargo com o dia, o nome e a regra; no dia, mostra que vale hoje
- [x] A demo `embargo-notice` mostra o anúncio junto do caso mais cheio da prévia, e as demos `crowded-notice` e `crowded-rematch` continuam sem cobrir a Mão

### Portões fechados

- [x] No Planejamento do dia, qualquer jogada de carta é recusada, da Mão e da Reserva: construção, Melhoria, Decreto, Poder (também o que descarta outro), Dádiva, Lendária e Cópia régia. Tudo passa por um ponto único, para as cartas novas das outras etapas ficarem cobertas
- [x] A carta recusada não gasta ouro e continua onde estava. A Mão mostra "Portões fechados: nenhuma carta hoje" ao tentar
- [x] Níveis, Obras, mover, trocar a Mão, guardar na Reserva e as escolhas pendentes continuam livres
- [x] No Planejamento seguinte as cartas voltam a poder ser jogadas
- [x] O bot não fica tentando jogar carta nesse dia: compra o que puder e batalha

### Verificação

- [x] Cenários no `Sim`: o Embargo do dia 5 aparece no dia 3 e continua o mesmo até a Batalha; o do dia 10 aparece no dia 8; a elite nasce sem Traço; o Chefe do dia 20 tem Embargo no anúncio; o do dia 15 e a revanche, não; Portões fechados recusa Mão e Reserva no dia e libera no seguinte
- [x] Testes puros dos Embargos possíveis e do sorteio sem repetição. Testes atuais que fixam o Traço da elite atualizados
- [x] GDD: a regra do Embargo, o Portões fechados e o fim do Traço da elite vão para as seções definitivas (Ondas, Traços, estrutura da run). "Embargo" sai de "Planejado" no glossário. A demo nova entra no `CLAUDE.md` _(a frase está em `.scratch/v10/demos/`; o coordenador a junta ao `CLAUDE.md`)_
