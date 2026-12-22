# 07: Pactos em vigor na tela

**What to build:** o jogador vê, no Planejamento e na Batalha, quais Pactos ainda valem e por quanto tempo: "Mercador: troca de Mão em dobro, 2 dias".

**Blocked by:** 05 (A Audiência abre, com o Mercador)

**Bloqueio externo:** nenhum

**Área de código:** ui

**Status:** ready-for-agent

- [ ] Cada efeito em vigor aparece com o visitante, um texto curto e o prazo: dias que faltam, "próxima Obra", "nesta Batalha" ou "para sempre"
- [ ] A lista lê o registro de efeitos da run, então um Pacto novo aparece sem mexer nesta tela
- [ ] O último dia é mostrado como "último dia", e o efeito some quando acaba
- [ ] Sem nenhum Pacto em vigor, nada aparece
- [ ] Cabe ao lado dos Traços permanentes, dos Decretos e dos Poderes, com 6 efeitos ao mesmo tempo, sem cobrir a Mão nem a prévia da Onda
- [ ] Testes puros dos textos e do prazo; conferência visual com a demo nova `pacts`, o caso mais cheio, na lista do `CLAUDE.md`
- [ ] GDD: a seção de Interface ganha a linha da lista
