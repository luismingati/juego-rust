# 16: Balanceamento da v9

**What to build:** medir a v9 com o bot contra a linha de base da v8 e ajustar só o conteúdo novo. Ondas, Chefes, Traços, Relíquias, Brasões, Tributo e as cartas antigas não mudam de número.

**Blocked by:** 01 a 15 (todos os tickets da v9)

**Status:** ready-for-agent

- [ ] `.scratch/v9/baseline.txt` salvo com o relatório das três políticas antes de qualquer ajuste, com 1000 runs e Brasão 0
- [ ] Comparação com `.scratch/v8/relatorio-final.txt` registrada nas notas: taxa de vitória, rodada final e ouro parado no Reinado
- [ ] Ajustes só em preço, Raridade, peso de sorteio e números de Doutrinas, Ápices, Fusões novas e das sete cartas novas
- [ ] Nenhum ajuste cria teto de valor nas cartas que multiplicam, copiam ou crescem (ADR 0002)
- [ ] Nenhuma Doutrina com taxa de escolha da política aleatória muito distante de 50% sem explicação nas notas
- [ ] A taxa de vitória da gulosa fica na faixa da v8, com a diferença registrada; se ficar fora, as notas dizem qual conteúdo novo puxou
- [ ] `.scratch/v9/relatorio-final.txt` salvo com o relatório depois dos ajustes; uma conferência com outras seeds registrada
- [ ] Uma rodada com Brasão V confere que o conteúdo novo não quebra a dificuldade mais alta
- [ ] A demo `horde` continua dentro do FPS da v8
- [ ] `CLAUDE.md` aponta as linhas de base e o relatório final da v9; versão do jogo atualizada
