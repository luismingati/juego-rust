# 09: A festa da Arca

**What to build:** abrir a Arca vira um momento da run. As construções sorteadas são reveladas uma a uma, com o suspense e o feixe da Lendária, em dourado.

**Blocked by:** 08 (Arca: níveis de graça depois do Decreto)

**Bloqueio externo:** nenhum

**Área de código:** ui (revelação, tela da Arca), debug

**Status:** ready-for-agent

- [ ] A Arca aparece fechada, treme com suspense e abre com feixe dourado; depois cada construção vira, uma de cada vez
- [ ] A animação reaproveita a revelação da Lendária, com a cor como opção; a revelação roxa da Mão não muda
- [ ] O tempo da abertura é o do relógio real, também com a Batalha em 2× ou 4×
- [ ] Um toque pula a animação, e só depois da revelação dá para recusar ou confirmar, para ninguém confirmar sem ver
- [ ] Ao confirmar, as construções que subiram brilham em dourado no Tabuleiro
- [ ] A tela cabe com 5 construções de nomes longos, em nível alto e com Lendária, sem cobrir os Lotes delas mais do que o necessário
- [ ] A demo `ark` mostra as cinco construções reveladas, uma delas recusada
- [ ] Testes puros dos tempos da revelação com 1, 3 e 5 construções
- [ ] A demo entra no `CLAUDE.md`, e o GDD descreve a abertura na seção de interface
