# 03: Juros com teto crescente

**What to build:** o teto de Juros deixa de ser fixo em 5 e passa a ser 5 + número da rodada. Os Juros continuam +1 a cada 10 de ouro guardado. Usura, o Aprimoramento do Mercado, as Relíquias de Juros e a Casa da Moeda continuam somando ao teto, e o Tesouro do Rei continua tirando o teto. O topo da tela mostra o teto atual junto dos Juros previstos.

**Blocked by:** 01 (Bot de balanceamento)

**Status:** ready-for-agent

- [ ] Teto de Juros por rodada em uma única função pura testada (base, crescimento por rodada e as somas que já existem), usada pela regra e pelo topo da tela, que hoje repetem a conta; números no `Balance`
- [ ] Teste no `Sim`: com o mesmo ouro guardado acima do teto antigo, os Juros da rodada 10 são maiores que os da rodada 1
- [ ] Testes de Usura, Tesouro do Rei, Relíquias e Casa da Moeda continuam passando com o teto novo
- [ ] Topo da tela mostra os Juros previstos e o teto da rodada, e "sem teto" com o Tesouro do Rei
- [ ] Textos das cartas e Relíquias que citam o teto conferidos
- [ ] Política poupadora do bot usa o teto da rodada
- [ ] GDD (Espólio) atualizado
