# 15: Bot escolhe Doutrina

**What to build:** o bot de balanceamento passa pelos níveis 5 e 8 sem travar e o relatório mostra o que ele escolheu, para o ticket de balanceamento ter o que medir.

**Blocked by:** 01 (Doutrina e Ápice na Arquearia), 02 (Doutrinas do Quartel), 03 (Doutrinas da Lançaria), 04 (Doutrinas do Monastério), 05 (Doutrinas da Torre)

**Status:** done

- [x] A escolha de Doutrina passa pela política (hoje o condutor sorteia todas as escolhas pendentes sem consultá-la); as outras escolhas continuam como estão
- [x] As três políticas respondem à escolha de Doutrina: a aleatória sorteia; a gulosa e a poupadora pegam a primeira opção
- [x] Nenhuma run do bot fica presa numa escolha pendente
- [x] O relatório mostra, por Doutrina, a taxa de escolha e a taxa de vitória das runs que a escolheram
- [x] O relatório mostra quantas construções chegaram ao nível 5 e ao nível 8 por run
- [x] A mesma seed com a mesma política dá sempre a mesma run
- [x] O bot não muda a forma de comprar níveis, cartas e Obras
- [x] Testes puros da escolha de cada política em estados montados à mão
- [x] A descrição do bot no `CLAUDE.md` cita as taxas novas do relatório

## Notas da implementação

- `choose_doctrine` em `src/bot/policy.rs`; Traço, Decreto, Aprimoramento e Especialização continuam sorteados pelo condutor.
- O relatório ganhou duas seções: construções que chegaram aos níveis 5 e 8, e Doutrinas (escolhida/oferecida, taxa, runs que escolheram e vitória dessas runs). A taxa de vitória de uma Doutrina só é comparável com a da sua par: quem chega ao nível 5 já é uma run que está indo bem, e a linha "nível 5" mostra essa base.
- A gulosa e a poupadora só testam as primeiras Doutrinas de cada par; as segundas só aparecem na aleatória.
