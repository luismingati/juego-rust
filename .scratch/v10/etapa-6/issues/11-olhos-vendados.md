# 11: Olhos vendados

**What to build:** com Olhos vendados, o jogador não vê a composição da Onda, os Traços nem o nome do Chefe, e o prêmio do Espólio vem em dobro.

**Blocked by:** 01 (O Presságio na fila e a primeira Mão que espera)

**Bloqueio externo:** nenhum

**Encaixe:** Vale na tela atual do Espólio; a tela nova da etapa 3 é conferida no ticket 12.

**Área de código:** ui, rounds, cards, debug

**Status:** done

- [x] Na prévia da Onda e nas opções do Espólio ficam escondidos: tipos e quantidades de inimigos, nomes e regras dos Traços da Onda, e nome e imagem do Chefe, inclusive no aviso e na Revanche
- [x] Continuam à mostra a Facção, a quantidade de Traços, o dia em que o Chefe chega, a Força extra e os Traços permanentes no topo, que o jogador escolheu
- [x] Só se esconde o que está nessa lista: uma linha nova na prévia, como o Embargo da etapa 5, aparece por padrão
- [x] A Onda é a mesma da run sem o Presságio; o bot continua lendo a composição
- [x] O prêmio dobra ao ser entregue: ouro ×2, duas Raras diferentes na Mão, reparo ×2 até a vida máxima, dois Decretos sorteados e duas expansões
- [x] A segunda parte de um prêmio que não couber vira o ouro grande, como já acontece hoje com o prêmio inteiro
- [x] A opção do Espólio mostra o prêmio já dobrado
- [x] Cenários no `Sim`: um por prêmio, com o ouro em dobro no Espólio e os outros no Planejamento seguinte; a Onda que chega é a planejada
- [x] Funções puras do texto escondido da prévia e do aviso do Chefe têm testes
- [x] Demo `blindfold` com o Espólio e a prévia escondidos, conferida em captura e listada no `CLAUDE.md`
- [x] Olhos vendados ligado no sorteio e a linha dele no GDD definitivo

## Notas para quem implementa

- São dois pontos de entrega: o ouro sai no começo do Espólio, e o resto no Planejamento seguinte.
- A regra atual da carta Rara só garante uma e não faz nada se a Mão já tiver uma. Aqui a Mão termina com pelo menos duas, sem tirar a Lendária. O Pacto do Mercador (etapa 4) precisa da mesma regra: se já existir, use a dele.

## Notas

- Só dobra o prêmio das opções do Espólio. O Decreto fixo depois da elite continua um.
- A expansão que não cabe vira o ouro grande no Espólio seguinte, como o prêmio de ouro.
- GDD e glossário fechados no fim da etapa. As frases do `CLAUDE.md` estão em `.scratch/v10/demos/`, e o coordenador as junta no fim da v10.
