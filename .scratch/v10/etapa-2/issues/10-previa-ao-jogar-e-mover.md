# 10: Prévia da Planta ao jogar e ao mover

**What to build:** antes de confirmar uma jogada ou um movimento, o Tabuleiro mostra a Planta que vai se formar ou se desfazer, para ninguém quebrar uma sem querer.

**Blocked by:** 01 (Leitura das Plantas), 09 (Painel "Plantas do reino" e o contorno)

**Bloqueio externo:** nenhum

**Área de código:** ui, board (view), debug

**Status:** done

- [x] Com uma carta de construção ou Melhoria selecionada e o mouse num Lote válido, o jogo compara o Tabuleiro de agora com o hipotético e contorna o que muda
- [x] A Planta que se forma tem o contorno na cor dela e o texto "Forma Fileira" (ou a que for); a que se desfaz tem um contorno diferente e o texto "Desfaz Praça"
- [x] Uma Fileira que só cresce ou encolhe mostra o tamanho novo, sem dizer que se desfez
- [x] Ao mover, a comparação usa a troca de lugar completa, contando os dois Lotes; largar em Lote inválido não mostra nada
- [x] Uma jogada pode formar e desfazer ao mesmo tempo, e as duas informações aparecem
- [x] Subir o nível de uma construção e jogar uma Lendária não mostram mudança
- [x] "Expandir território" passa pela mesma comparação; como só acrescenta Lotes vazios, nunca mostra mudança, e um teste garante isso
- [x] Jogar, mover e qualquer ordem futura chamam a mesma função de Tabuleiro hipotético e comparação; o Tabuleiro real não muda antes da confirmação
- [x] Testes puros da prévia ao jogar construção, jogar Melhoria, mover para Lote vazio e trocar com Lote ocupado; um cenário no `Sim` confere que o resultado da jogada é o que a prévia dizia
- [x] Demo `plan-preview`: uma carta selecionada sobre um Lote que forma uma Planta e desfaz outra
- [ ] GDD e a lista de demos do CLAUDE.md atualizados _(documentos: feitos de uma vez no fim da etapa)_

## Notas

- Uma carta só cai em Lote vazio, e ocupar um Lote vazio nunca desfaz uma Planta. Por isso a demo `plan-preview` usa um movimento, o único caso que forma uma e desfaz outra.
