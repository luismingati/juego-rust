# 14: Plantas e expansões no relatório do bot

**What to build:** o relatório de balanceamento diz, por política, quantas runs formaram cada Planta e quantas delas venceram, e a taxa de vitória pela quantidade de expansões.

**Blocked by:** 01 (Leitura das Plantas)

**Bloqueio externo:** nenhum

**Área de código:** bot

**Status:** done

- [x] O registro da run guarda os tipos de Planta que estavam formados ao começar alguma Batalha e quantas expansões o Tabuleiro teve, compradas ou grátis
- [x] Os dois param de contar no primeiro Chefe derrubado ou na derrota, para o Reinado não inflar a comparação
- [x] O relatório ganha, por Planta: runs que a formaram, taxa entre todas as runs e taxa de vitória delas, ao lado da taxa das que não a formaram
- [x] O relatório ganha a taxa de vitória para 0, 1, 2, 3 e 4 expansões, com o número de runs de cada grupo; grupo vazio não quebra a conta
- [x] O bot continua sem procurar Plantas nem Terrenos
- [x] A mesma seed com a mesma política dá o mesmo relatório, com uma ou várias threads
- [x] Testes do registro e da conta do relatório
- [x] A descrição do bot no CLAUDE.md e no GDD cita as linhas novas _(no CLAUDE.md, a frase está em `.scratch/v10/demos/relatorio-do-bot-etapa-2.md`, para o coordenador juntar)_
