# 15: Decreto Espólio das ruínas

**What to build:** um Decreto Raro novo, de 60 de ouro, em que cada Demolição dá +3% de dano às tropas, para sempre. Demolir vira uma build.

**Blocked by:** 02 (Demolir uma construção pelo painel)

**Bloqueio externo:** nenhum

**Área de código:** cards (catálogo, Decretos, crescimento), units (dano), board (Ficha)

**Status:** ready-for-agent

- [ ] A carta entra no catálogo com nome, texto, Raridade, preço e Arquétipo de Morte, e pode ser copiada pela Cópia régia
- [ ] Cresce uma vez por cópia ativa a cada Demolição de algo que já passou por uma Batalha. Demolições antes do Decreto não contam
- [ ] Demolir algo jogado no mesmo dia só devolve o ouro
- [ ] O bônus não tem teto e multiplica o dano das tropas junto dos outros Decretos, como a Crônica de guerra; Torres não recebem
- [ ] O acumulado fica junto do Decreto e aparece na lista de Decretos e na Ficha
- [ ] Cenários no `Sim`: cresce com uma construção que já lutou, não com uma do mesmo dia; duas cópias crescem em dobro; o dano das tropas sobe e o da Torre não
- [ ] Testes que fixam o total de cartas e de Decretos atualizados
- [ ] GDD atualizado com a carta na tabela definitiva
