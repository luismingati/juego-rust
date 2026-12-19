# 07: Espólio, Juros e escolha do inimigo

Spec: [Reino de cartas](../spec.md)

**What to build:** O Espólio fica completo. Ele mostra:
- o ouro ganho por fonte: renda, abates e Juros (+1 a cada 10 guardados, teto 5);
- o relatório da Batalha: dano causado e abates por construção;
- 2 facções para a próxima rodada, cada uma com composição e prêmio (ouro extra ou carta rara garantida na próxima Mão).

Nas rodadas 5, 10 e 15 a facção é fixa e não há escolha. A prévia da Onda no Planejamento segue a facção escolhida.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Testes puros: Juros com teto, ouro por fonte, geração das duas opções de facção com seed.
- [ ] Teste de simulação: escolher a facção Amarela gera uma onda amarela e paga o prêmio.
- [ ] Teste de simulação: o relatório soma corretamente o dano e os abates por construção.
- [ ] Captura do Espólio.
