# 00: Ponto único de dano

**What to build:** um prefactor sem mudança de comportamento. Hoje só os acertos comuns passam pela defesa do alvo; Poderes, explosões e o Golpe de misericórdia descontam a vida direto. Todo dano causado a um inimigo passa a entrar por um mesmo ponto, que sabe o valor, a origem (tropa, Torre, Torreão, Poder ou reação) e o alvo. É esse ponto que as Doutrinas de "dano de todas as fontes" (Fornalha, Alarme) e a Façanha de maior golpe vão usar.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Todo dano a um inimigo (acerto de tropa, Torre, Torreão, Poderes, Morte explosiva, Retribuição, Golpe de misericórdia e dano em área das Especializações) entra por um único ponto
- [ ] O ponto recebe valor, origem e alvo, e aplica as reduções que cada tipo de dano já sofre hoje (a Blindada não reduz Poderes; o Guardião reduz tudo)
- [ ] A perda de vida da Exaustão continua fora dele
- [ ] O ponto aceita um multiplicador de dano recebido por alvo, que hoje vale sempre 1
- [ ] Nenhum número do jogo muda: o relatório do bot com as mesmas seeds e políticas sai idêntico ao de antes, e isso fica registrado nas notas
- [ ] A autoria do abate, o relatório da Batalha e o ouro por abate continuam iguais
- [ ] Os testes atuais passam sem mudar o que verificam
