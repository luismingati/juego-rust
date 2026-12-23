# 09: A festa da Arca

**What to build:** abrir a Arca vira um momento da run. As construções sorteadas são reveladas uma a uma, com o suspense e o feixe da Lendária, em dourado.

**Blocked by:** 08 (Arca: níveis de graça depois do Decreto)

**Bloqueio externo:** nenhum

**Área de código:** ui (revelação, tela da Arca), debug

**Status:** done

- [x] A Arca aparece fechada, treme com suspense e abre com feixe dourado; depois cada construção vira, uma de cada vez
- [x] A animação reaproveita a revelação da Lendária, com a cor como opção; a revelação roxa da Mão não muda
- [x] O tempo da abertura é o do relógio real, também com a Batalha em 2× ou 4×
- [x] Um toque pula a animação, e só depois da revelação dá para recusar ou confirmar, para ninguém confirmar sem ver
- [x] Ao confirmar, as construções que subiram brilham em dourado no Tabuleiro
- [x] A tela cabe com 5 construções de nomes longos, em nível alto e com Lendária, sem cobrir os Lotes delas mais do que o necessário
- [x] A demo `ark` mostra as cinco construções reveladas, uma delas recusada
- [x] Testes puros dos tempos da revelação com 1, 3 e 5 construções
- [x] A demo entra no `CLAUDE.md`, e o GDD descreve a abertura na seção de interface _(a frase está em `.scratch/v10/demos/`; o coordenador a junta ao `CLAUDE.md`)_
