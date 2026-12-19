# 02: Formação da Linha de frente

**What to build:** as tropas aliadas formam uma parede. A Linha de frente fica na Linha de reunião numa linha vertical, com espaçamento fixo, centralizada na altura do grupo inimigo que se aproxima e deslizando conforme ele se move. Guerreiros ficam na primeira fileira e lanceiros logo atrás, atacando por cima graças ao alcance maior. Sem guerreiros, os lanceiros sobem para a primeira fileira. Quem morre é substituído por quem está atrás na mesma altura; sem reservas, a linha se aperta para o centro. No choque, cada unidade bate em quem está em contato com ela, sem trocar de alvo atravessando a briga.

**Blocked by:** 01 (Choque de linhas por Peso)

**Status:** done

- [x] Função pura que monta as vagas da formação a partir das unidades, da altura da ameaça e da posição da linha, com testes: guerreiros na frente, lanceiros atrás, lanceiros sobem sem guerreiros, aperto para o centro com poucas unidades, sobras identificadas para o contorno do ticket 07
- [x] Teste no `Sim`: a Linha de frente forma uma linha vertical na Linha de reunião, guerreiros à frente dos lanceiros
- [x] Teste no `Sim`: a linha acompanha a altura de um inimigo que se aproxima por cima ou por baixo
- [x] Teste no `Sim`: quando um guerreiro da frente morre, quem está atrás fecha o buraco
- [x] Lanceiros na segunda fileira causam dano no inimigo em contato com a primeira
- [x] Quem está em contato com um inimigo não troca de alvo; a escolha por distância e ameaça ao castelo vale só para quem ainda não está no choque
- [x] Testes antigos que fixam o alvo mais próximo no campo todo são atualizados para a nova regra
- [x] Captura de uma Batalha mostrando a parede formada

## Decisões

- A formação mora em `src/units/formation.rs` (`form_line`, números em `Balance.formation`). A largura da frente é o número de guerreiros ou metade da Linha de frente, o que for maior, limitada pelo tamanho do grupo inimigo (mínimo 3, máximo 6 colunas). Lanceiros ficam logo atrás de quem ocupa cada coluna (0,65 tile atrás, dentro do alcance de 1,75 tile). Quem não cabe nas duas fileiras fica numa reserva atrás (`Rank::Reserve`) e é devolvido por `Formation::spares()` para o contorno do ticket 07.
- A atribuição das vagas preserva a ordem de altura (`match_in_order`), por isso o lanceiro na mesma altura de um guerreiro que morreu sobe para o buraco e a linha não troca as pessoas de lugar.
- Sem ameaça, a linha fica na Linha de reunião, centrada no Tabuleiro. Com ameaça (o grupo em volta do inimigo de maior ameaça ao castelo), ela se centra na altura do grupo e, como a Zona de interceptação ainda não existe, avança para encontrá-lo; primeiro desliza na vertical até ficar alinhada, depois avança. No choque, o `x` da linha passa a ser o da briga (mediana de quem está em contato) e a altura continua sendo a do grupo inimigo.
- Quem está em contato (`contact_reach`) bate no inimigo em contato e não troca de alvo; quem não está escolhe por distância e ameaça ao castelo, mas fica na vaga. Só quem está na primeira fileira dá um passo à frente quando o alvo está a até 2 tiles (`step_in_reach`), para não ficar parado levando golpe de lanceiro.
- A lentidão de 30% em contato (`Engaged`) foi mantida. Medindo o vai-e-vem do teste de 8 contra 8 (limite de 128 px): com 0,3 o pior fica em ~110 px; com 0,6 passou de 170 px; sem lentidão (1,0) ficou entre 270 px e 1.800 px, conforme o espaçamento das fileiras. A regra de não trocar de alvo no contato não basta para dispensar a lentidão.
- Demo `JUEGO_DEMO=wall` mostra a parede formada diante de uma Investida.
