# 11: Traçado régio

**What to build:** uma Dádiva Incomum de 35 de ouro que sobe 1 nível, até o fim da run, de uma Planta formada à escolha do jogador. O nível é do tipo de Planta e fica mesmo se o desenho se desfizer.

**Blocked by:** 01 (Leitura das Plantas), 06 (Fileira e Praça)

**Bloqueio externo:** etapa 1, 01 (Carta com Selo opcional na Mão e na Reserva)

**Encaixe:** A etapa 1 troca o que a Mão e a Reserva guardam; se as duas andarem juntas, este ticket é mais simples depois da carta com Selo

**Área de código:** cards, ui, bot, board

**Status:** done

- [x] A carta entra no catálogo como Dádiva, com arte, preço e texto, e só é sorteada com pelo menos uma Planta formada
- [x] Jogar a carta abre a escolha entre os tipos de Planta formados agora, com o bônus de antes e o de depois; cancelar não gasta nada, como na Cópia régia
- [x] Confirmar cobra o preço, gasta a carta e sobe 1 nível do tipo: +20 pontos na Fileira ou na Praça, +1 nível na Guarnição, ou mais uma contagem no Pátio; sem teto
- [x] Sem Planta formada na hora de jogar (ex.: guardada na Reserva), a carta fica apagada com o motivo "Nenhuma Planta formada"
- [x] Funciona da Mão e da Reserva, e é recusada com uma escolha de prêmio pendente, como as outras cartas
- [x] O nível aparece no painel "Plantas do reino" e na Ficha pelo número novo, sem mudança extra nesses lugares
- [x] O bot, em todas as políticas, usa a carta na Planta formada com mais Lotes; no empate, na primeira pela ordem Fileira, Praça, Guarnição, Pátio
- [x] Cenários no `Sim`: a carta sobe a Fileira, e o dano da Batalha seguinte cresce; com o desenho desfeito e refeito, o nível continua; duas cartas somam; a run nova volta a zero; a carta não sai na Mão sem Planta formada
- [x] Testes que fixam o total de cartas e o teste de política do bot atualizados
- [ ] GDD: a carta entra na tabela definitiva de Dádivas, e a regra do nível, junto das Plantas _(documentos: feitos de uma vez no fim da etapa)_
