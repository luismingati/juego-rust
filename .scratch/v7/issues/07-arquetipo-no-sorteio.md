# 07: Arquétipo no sorteio

**What to build:** cada carta pode ter a marca de um Arquétipo (Morte, Abate, Cura ou Ouro), e cartas de um Arquétipo que o jogador já tem pesam o dobro no sorteio.
- Marcas das cartas atuais:
  - **Morte**: Pacto de sangue, Morte explosiva, Mártires, Cemitério;
  - **Abate**: Espólio de guerra, Tesouraria;
  - **Cura**: Monastério, Altar, Cura divina;
  - **Ouro**: Mercado, Usura.
- O jogador "tem" um Arquétipo quando tem uma carta dele: construção ou Melhoria no Tabuleiro, Decreto ativo ou Poder num espaço.
- O peso vale na Mão, na escolha pós-elite e no Decreto de prêmio do Espólio, e se multiplica com o peso atual de construção que pode subir de nível.
- A marca não aparece para o jogador.

**Blocked by:** 05 (Espólio com 3 opções), 06 (Escolha pós-elite)

**Status:** ready-for-agent

- [ ] Marca opcional de Arquétipo no catálogo, no máximo uma por carta
- [ ] Arquétipos que o jogador tem, em função pura testada (Tabuleiro, Decretos e Poderes); o sorteio da Mão passa a receber os Decretos ativos, que hoje não recebe
- [ ] Peso de Arquétipo no sorteio em função pura; número no `Balance`
- [ ] Teste por amostragem: com um Cemitério no Tabuleiro, as cartas de Morte aparecem mais do que sem ele; cartas sem marca não mudam
- [ ] Teste por amostragem: o mesmo peso vale na escolha pós-elite e no Decreto de prêmio
- [ ] Os testes atuais de participação por raridade e do contador de azar continuam passando
- [ ] GDD (Sorteio da Mão) atualizado
