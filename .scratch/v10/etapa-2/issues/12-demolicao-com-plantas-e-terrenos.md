# 12: Demolição com Plantas e Terrenos

**What to build:** antes do segundo clique que confirma a Demolição, o jogador vê a Planta que vai se desfazer. Depois dela, o Terreno continua no Lote.

**Blocked by:** 03 (Terrenos sorteados e o Pasto), 06 (Fileira e Praça), 10 (Prévia da Planta ao jogar e ao mover)

**Bloqueio externo:** etapa 1, 03 (Demolir Melhorias e Lendárias)

**Encaixe:** etapa 1: a Demolição pelo painel do Lote, com o ouro que volta e a confirmação em dois cliques

**Área de código:** ui, board

**Status:** done

- [x] Com a confirmação da Demolição aberta, o Tabuleiro mostra as Plantas que se desfazem, se formam ou mudam de tamanho, pela mesma comparação da jogada e do movimento
- [x] Cancelar tira a prévia e nada muda
- [x] Vale para construção e Melhoria: demolir a do meio desfaz a Guarnição ou o Pátio
- [x] Demolir por qualquer caminho (painel, Pira, fim da Efêmera) relê as Plantas na hora e mantém o Terreno do Lote
- [x] A construção nova no mesmo Lote aproveita o Terreno que ficou
- [x] Cenários no `Sim`: três Quartéis em linha, demolir o do meio tira o bônus na Batalha seguinte; o nível do Traçado régio não muda; demolir num Pasto e reconstruir dá a tropa a mais
- [ ] GDD: a regra "Mudanças" das Plantas e "O Terreno nunca some" passam a citar a Demolição na forma definitiva _(documentos: feitos de uma vez no fim da etapa)_
