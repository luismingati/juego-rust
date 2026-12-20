# 05: Espólio com 3 opções e prêmio pelo risco

**What to build:** a escolha do inimigo no Espólio passa de 2 para 3 opções, e o prêmio deixa de vir da Facção.
- As opções são sempre Vermelha, Amarela e Roxa, nessa ordem. A escolha já existe para a rodada 2, como hoje: ali as três opções vêm sem Traço e com o prêmio de ouro pequeno. As elites e o chefe continuam fixos.
- Da rodada 3 à 8, as opções têm 0, 1 e 1 Traços. Da rodada 9 em diante, têm 0, 1 e 2. Qual Facção recebe cada quantidade é sorteado, e os Traços de opções diferentes são diferentes.
- O prêmio vem do número de Traços e aparece na opção antes da escolha:
  - **0**: ouro pequeno (o prêmio atual da Vermelha);
  - **1**: um entre ouro maior, Rara garantida na próxima Mão e reparo do castelo;
  - **2**: um entre Decreto aleatório grátis e "Expandir território" grátis.
- Um prêmio que não pode ser entregue não entra no sorteio (expandir com o Tabuleiro 5×5, reparo com o castelo inteiro).
- O ouro é pago no Espólio da Onda escolhida, como hoje. A Rara, o reparo, o Decreto e a expansão chegam no começo do Planejamento seguinte.
- Se na entrega o prêmio não puder mais ser dado (castelo inteiro, Tabuleiro 5×5), vira o ouro maior.

**Blocked by:** 04 (Traços de Onda)

**Status:** ready-for-agent

- [ ] Sorteio das 3 opções em função pura testada: três Facções, quantidades de Traço por rodada, Traços diferentes entre opções, mesma seed dá o mesmo resultado
- [ ] Sorteio do prêmio por número de Traços em função pura testada, sem prêmios que não podem ser entregues
- [ ] Prêmios novos: reparo do castelo, Decreto grátis e expansão grátis, entregues no começo do Planejamento seguinte; valores no `Balance`
- [ ] Testes de "duas opções" e de "prêmio pela Facção" atualizados
- [ ] Entrega da Rara sem zerar as trocas grátis da Mão; teste
- [ ] Teste no `Sim`: um prêmio que deixou de ser possível entre o sorteio e a entrega vira o ouro maior
- [ ] Testes no `Sim`: as opções para a rodada 2 são três Facções sem Traço; as opções para a rodada 3 são três Facções com exatamente uma sem Traço; escolher uma opção planeja a Onda com aquela Facção e aqueles Traços; cada tipo de prêmio é entregue como mostrado
- [ ] Teste no `Sim`: com o Tabuleiro 5×5, nenhuma opção oferece expansão
- [ ] Tela do Espólio com 3 opções, cada uma com composição, Traços e prêmio
- [ ] O bot escolhe entre as 3 opções ao acaso
- [ ] Demo `traits`; `CLAUDE.md` e GDD (Espólio e Ondas) atualizados
