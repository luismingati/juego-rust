# 07: Pactos em vigor na tela

**What to build:** o jogador vê, no Planejamento e na Batalha, quais Pactos ainda valem e por quanto tempo: "Mercador: troca de Mão em dobro, 2 dias".

**Blocked by:** 05 (A Audiência abre, com o Mercador)

**Bloqueio externo:** nenhum

**Área de código:** ui

**Status:** done

- [x] Cada efeito em vigor aparece com o visitante, um texto curto e o prazo: dias que faltam, "próxima Obra", "nesta Batalha" ou "para sempre"
- [x] A lista lê o registro de efeitos da run, então um Pacto novo aparece sem mexer nesta tela
- [x] O último dia é mostrado como "último dia", e o efeito some quando acaba
- [x] Sem nenhum Pacto em vigor, nada aparece
- [x] Cabe ao lado dos Traços permanentes, dos Decretos e dos Poderes, com 6 efeitos ao mesmo tempo, sem cobrir a Mão nem a prévia da Onda
- [x] Testes puros dos textos e do prazo; conferência visual com a demo nova `pacts`, o caso mais cheio, na lista do `CLAUDE.md`
- [ ] GDD: a seção de Interface ganha a linha da lista

## Notas

- A lista fica embaixo dos Decretos, com 176 px de largura, para não cobrir os Lotes do Tabuleiro 3×3.
- Quando os Juros estão parados, a previsão no topo diz "(sem Juros)".
- O GDD e o glossário entram na passada de documentos do fim da etapa.
