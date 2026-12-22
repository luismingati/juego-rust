# 12: Dica de Fusão no conjunto do Espólio

**What to build:** ao escolher o inimigo, o jogador vê no conjunto da Facção qual carta combina com uma Fusão: o brilho roxo, sem texto, quando ela é o único Ingrediente que falta, e o nome da Fusão quando já foi descoberta. É a mesma regra das cartas na Mão.

**Blocked by:** 08 (Torre do ermo)

**Bloqueio externo:** etapa 3, 04 (O conjunto da Facção na carta do Espólio)

**Encaixe:** etapa 3: a tela nova do Espólio com o conjunto de cada Facção desenhado carta por carta

**Área de código:** ui (Espólio), cards (dicas)

**Status:** done

- [x] A dica do Espólio usa a mesma função pura da dica da Mão, sem regra nova
- [x] Antes da descoberta, só o brilho roxo; depois, "Combina com" e o nome; depois de jogada a Lendária, nada
- [x] Uma carta que já saiu do conjunto e está apagada continua mostrando a dica sem parecer disponível
- [x] A carta de Facção na Mão mostra a dica do mesmo jeito que as cartas comuns, conferido com a Clareira
- [x] Cenário no `Sim`: com uma Torre madura e sem Clareira, o conjunto da Amarela mostra o brilho e as outras Facções não; com a Fusão descoberta, mostra o nome
- [x] A demo do Espólio com conjuntos ganha uma carta com o brilho e outra com o nome, sem cortar o texto mais longo
- [x] GDD: a regra da dica da carta de Facção vai para a forma definitiva (vai no fechamento da etapa, num commit só de documentos)

## Notas

- A demo `faction-cards` ganhou uma Torre e um Quartel maduros, com os Renegados já descobertos.
