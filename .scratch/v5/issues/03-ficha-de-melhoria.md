# 03: Ficha de Melhoria

**What to build:** parado com o mouse por cerca de 0,3 s sobre uma Melhoria posicionada, no Planejamento ou na Batalha, o jogador vê a Ficha:
- a Área de influência fica destacada no Tabuleiro;
- as construções que estão sendo afetadas ficam contornadas;
- um painel mostra nome, formato, efeito e quantas construções a Melhoria afeta (ex.: "Forja · Cruz · +25% de dano · afetando 2 construções").

A Ficha some quando o mouse sai do Lote. Ela não aparece com uma carta da Mão selecionada nem durante o Mover, e o clique continua servindo para Mover.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Função pura que monta a Ficha de uma Melhoria a partir do Tabuleiro e do `Balance`: nome, formato, efeito, Lotes da área e construções afetadas; testes
- [ ] Atraso para abrir e fechamento ao sair do Lote
- [ ] Destaque da área e contorno das afetadas usando o mesmo mecanismo de destaque de Lotes da Mão
- [ ] Funciona no Planejamento e na Batalha; não aparece com carta selecionada nem durante o Mover
- [ ] O painel não bloqueia o clique no Tabuleiro
