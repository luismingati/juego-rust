# 15: Bot escolhe Doutrina

**What to build:** o bot de balanceamento passa pelos níveis 5 e 8 sem travar e o relatório mostra o que ele escolheu, para o ticket de balanceamento ter o que medir.

**Blocked by:** 01 (Doutrina e Ápice na Arquearia), 02 (Doutrinas do Quartel), 03 (Doutrinas da Lançaria), 04 (Doutrinas do Monastério), 05 (Doutrinas da Torre)

**Status:** ready-for-agent

- [ ] A escolha de Doutrina passa pela política (hoje o condutor sorteia todas as escolhas pendentes sem consultá-la); as outras escolhas continuam como estão
- [ ] As três políticas respondem à escolha de Doutrina: a aleatória sorteia; a gulosa e a poupadora pegam a primeira opção
- [ ] Nenhuma run do bot fica presa numa escolha pendente
- [ ] O relatório mostra, por Doutrina, a taxa de escolha e a taxa de vitória das runs que a escolheram
- [ ] O relatório mostra quantas construções chegaram ao nível 5 e ao nível 8 por run
- [ ] A mesma seed com a mesma política dá sempre a mesma run
- [ ] O bot não muda a forma de comprar níveis, cartas e Obras
- [ ] Testes puros da escolha de cada política em estados montados à mão
- [ ] A descrição do bot no `CLAUDE.md` cita as taxas novas do relatório
