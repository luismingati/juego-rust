# 13: Contorno roxo na prévia da Fileira

**What to build:** quando só falta a Fileira para uma Fusão, a prévia da jogada que a completa mostra o contorno em roxo, antes de confirmar. Com a Fusão já descoberta, mostra também o nome dela.

**Blocked by:** 11 (Irmandade de armas)

**Bloqueio externo:** etapa 2, 10 (Prévia da Planta ao jogar e ao mover)

**Encaixe:** etapa 2: a prévia que compara as Plantas de antes e depois ao jogar, mover, demolir e expandir, com o contorno no Tabuleiro

**Área de código:** cards (dicas), ui, board

**Status:** done

- [x] O contorno fica roxo só quando a Vanguarda está ativa, a jogada forma uma Fileira e a Lendária ainda não foi jogada; nos outros casos, mantém a cor normal da Planta
- [x] Vale para jogar e para mover, porque as duas usam a mesma prévia
- [x] Com a Fusão descoberta, a prévia mostra "Combina com Irmandade de armas", com as mesmas regras da dica das cartas
- [x] Teste puro da dica de Planta: falta a Fileira, falta também a Vanguarda, já descoberta e já jogada
- [x] Cenário no `Sim`: segurar a carta que completa a Fileira acende a dica, e confirmar a jogada traz a Lendária na Mão seguinte
- [x] Demo nova `row-hint`, com o contorno roxo na prévia, citada no `CLAUDE.md` (a frase está em `.scratch/v10/demos/`; o `CLAUDE.md` é juntado no fim da v10)
- [x] GDD: a regra da dica da Planta vai para a forma definitiva (vai no fechamento da etapa, num commit só de documentos)

## Notas

- O contorno roxo pede a Vanguarda ativa e a Fileira como único Ingrediente que falta. O texto "Combina com Irmandade de armas" aparece sempre que a Fusão já foi descoberta e ainda não foi jogada, como nas cartas.
