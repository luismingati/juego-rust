# 06: Escolha de Decreto pós-elite

**What to build:** vencer as rodadas 5 e 10 abre a escolha de 1 entre 3 Decretos, grátis.
- Os 3 Decretos são diferentes entre si e podem repetir um que o jogador já tem (Decretos acumulam).
- A escolha usa a tela de escolha genérica, com as opções desvirando como a Mão, e bloqueia o Planejamento seguinte até ser feita.
- O Decreto escolhido fica ativo na hora, sem cobrar ouro.
- A raridade melhorada da Mão depois da elite sai do jogo.

**Blocked by:** 01 (Bot de balanceamento)

**Status:** ready-for-agent

- [ ] Sorteio de 3 Decretos diferentes em função pura testada; as opções não mudam se a tela for reaberta
- [ ] Escolha pendente e resposta na lógica, visíveis ao `Sim` (hoje o estado da tela de escolha é só de view)
- [ ] Tela de escolha atendendo três origens (Aprimoramento, Especialização e Decreto): uma não apaga a pendência da outra nem lê a resposta da outra; teste com uma construção chegando ao nível 3 enquanto a escolha de Decreto está pendente
- [ ] Escolha pendente depois de vencer uma elite, bloqueando o Planejamento e a Batalha
- [ ] Raridade melhorada pós-elite removida do sorteio da Mão e do `Balance`; testes dessa regra removidos
- [ ] Testes no `Sim`: vencer a rodada 5 deixa a escolha pendente e a Batalha bloqueada; escolher ativa o Decreto sem mudar o ouro; escolher um Decreto que já está ativo acumula
- [ ] Teste no `Sim`: uma rodada comum vencida não abre a escolha
- [ ] Tela de escolha com os 3 Decretos e a revelação
- [ ] O bot escolhe ao acaso
- [ ] Demo `elite-choice`; `CLAUDE.md` e GDD (Estrutura da run) atualizados
