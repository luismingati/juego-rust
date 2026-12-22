# 08: Selo na carta, no Lote e na Ficha

**What to build:** o jogador vê o Selo na carta, com a regra e o preço já ajustado, vê o efeito no canto do Lote e lê na Ficha o que o Selo fez nas contas.

**Blocked by:** 04 (Cantos fixos do Lote), 07 (Dourada na construção e na Melhoria)

**Bloqueio externo:** nenhum

**Área de código:** ui (Mão, revelação, Reserva), board (Ficha e sprites)

**Status:** done

- [x] A carta na Mão e na Reserva mostra o nome do Selo e a regra em uma linha, sem esconder o texto da carta nem a dica de Fusão, também com 6 cartas e 2 espaços de Reserva
- [x] O preço mostrado já é o do Selo; com o ponteiro ou o arraste sobre um Lote em que o Selo não passa, a carta mostra o preço normal e o motivo
- [x] No canto do Lote, a marca mostra o efeito: "+5", "×2", "−5", cadeado ou os dias que faltam. O desenho dos cinco fica pronto numa função pura, com teste, e os Selos seguintes só passam a usá-lo
- [x] A marca some na Batalha e volta no Planejamento
- [x] A Ficha mostra o nome, a regra e o que o Selo fez nas contas daquele Lote, no Planejamento e na Batalha
- [x] A demo `seals` mostra a Mão com cartas de Selos diferentes, e a `board-marks` ganha Selos nos Lotes; as duas estão na lista do `CLAUDE.md`
- [x] Capturas conferidas na maior Mão e no Tabuleiro 5×5
- [x] GDD atualizado na seção de Interface

## Notas

- A arte da carta encolhe para dar lugar ao Selo e às notas.
- O jogo não tem arraste de carta: a carta é selecionada e o preço acompanha o Lote sob o ponteiro.
- O GDD, o GLOSSARY e a frase da demo no CLAUDE.md entram no lote de documentação do fim da etapa.
