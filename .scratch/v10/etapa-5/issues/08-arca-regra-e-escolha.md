# 08: Arca: níveis de graça depois do Decreto

**What to build:** vencer uma elite ou derrubar um Chefe do Reinado dá uma Arca, além do Decreto. Ela abre no Planejamento seguinte, logo depois da escolha do Decreto, e dá +1 nível a 1, 3 ou 5 construções sorteadas. O jogador pode recusar o nível de cada uma antes de confirmar. A tela é simples e funcional; a festa vem no ticket 09.

**Blocked by:** None nesta etapa

**Bloqueio externo:** etapa 4, 01 (Fila única de escolhas); etapa 4, 04 (Níveis de graça numa construção)

**Área de código:** rounds (fila de escolhas, estado da run), board (níveis), cards (regra do prêmio), ui, bot

**Status:** done

- [x] A Arca vem pela mesma regra da escolha de Decreto pós-elite, numa função única para as duas: eliminar a Onda de elite, ou derrubar um Chefe do Reinado, inclusive na revanche. Com Vazamento na elite, não vem nem o Decreto nem a Arca. O primeiro Chefe dá o Decreto, mas não a Arca
- [x] Na fila de escolhas, a Arca vem depois do Decreto e antes do Aprimoramento. Enquanto espera, nenhuma outra ordem do Planejamento é aceita, e o "Batalhar" diz "Abra a Arca antes de batalhar"
- [x] A quantidade (60% para 1, 30% para 3, 10% para 5) e as construções são sorteadas ao abrir, sem repetir construção. Com menos construções que o sorteado, cada uma sobe uma vez. As chances ficam no `Balance`
- [x] Vale para qualquer construção, também Mercado, Torre e Lendária, e acima do nível 3. O Alojamento no nível 3 fica fora do sorteio, porque não pode subir
- [x] Sem nenhuma construção que possa subir, a Arca se resolve sozinha e não trava o jogo
- [x] A tela mostra cada construção com o ícone, o nome, o nível de agora e o próximo, e o Lote dela destacado no Tabuleiro. Um toque recusa ou volta a aceitar, e "Confirmar" aplica. Todas começam aceitas
- [x] Recusar deixa a construção como estava, e dá para recusar todas
- [x] O nível é de graça e abre as escolhas normais, uma de cada vez: Aprimoramento, Especialização, Doutrina e o aviso do Ápice
- [x] O sorteio só acontece uma vez: fechar a pausa ou esperar não muda o resultado. A run nova começa sem Arca pendente
- [x] O bot aceita todos os níveis
- [x] Cenários no `Sim`: vencer a elite abre o Decreto e depois a Arca; Vazamento não abre nenhum; o Chefe do dia 15 não dá Arca e o do dia 20 dá, também na revanche; do nível 4 para o 5 abre a Doutrina; recusar mantém o nível; menos construções que o sorteado sobem uma vez cada; ordens recusadas enquanto a Arca espera
- [x] Testes puros da quantidade, do sorteio e da ordem da fila com tudo pendente
- [ ] GDD: a regra da Arca vai para a seção definitiva, junto da escolha pós-elite. "Arca" sai de "Planejado" no glossário _(vai no commit de documentos da etapa)_
