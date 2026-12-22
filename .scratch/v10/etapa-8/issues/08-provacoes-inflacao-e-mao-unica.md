# 08: Provações: Inflação e Mão única

**What to build:** as duas Provações que mexem em jogar cartas. Na Inflação, cada carta comprada encarece as próximas em 1 de ouro. Na Mão única, só dá para jogar 2 cartas por dia, contando as da Reserva.

**Blocked by:** 01: A run guarda Casa, regra e Provação; 02: Preço e sorteio de cartas seguem as regras da run

**Bloqueio externo:** nenhum

**Encaixe:** O Selo no preço está no ticket 17

**Área de código:** cards, ui (Mão), bot

**Status:** ready-for-agent

- [ ] Inflação: o preço de toda carta sobe 1 por carta já comprada na run, depois da Casa e do Selo e sem ser reduzido por eles; a Mão e a Reserva mostram o preço já aumentado
- [ ] Inflação: conta carta da Mão, da Reserva, troca de Poder e Cópia régia; prêmio grátis, nível pago, Obra e troca de Mão não contam nem encarecem
- [ ] Mão única: a terceira carta do dia é recusada, com o motivo na tela e sem cobrar ouro, também se vier da Reserva, da troca de Poder ou da Cópia régia; no dia seguinte a conta recomeça
- [ ] Mão única: a tela mostra quantas cartas ainda dá para jogar no dia; guardar na Reserva não gasta uma
- [ ] As contagens zeram na run nova
- [ ] O bot respeita o limite e o preço novo: uma run inteira de cada política termina nas duas Provações sem ficar presa
- [ ] Cenários no `Sim`: a segunda carta custa 1 a mais; a terceira é recusada, também da Reserva
- [ ] GDD: as duas regras na seção definitiva de Provações; glossário: Provação sai de "Planejado", se ainda estiver lá
