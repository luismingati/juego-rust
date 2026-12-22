# 03: A Onda do dia pode mudar no Planejamento

**What to build:** prefactor. Um efeito da run pode mudar a Onda do próprio dia, já escolhida: mais orçamento, Traços a mais e ouro multiplicado. O plano é refeito antes da Batalha, e a prévia mostra o resultado na hora. Hoje a Onda guarda só 2 Traços sorteados e descarta em silêncio o que passa disso, então é preciso abrir espaço até o limite de 5 contando os permanentes.

**Blocked by:** 02 (Registro de efeitos da run)

**Bloqueio externo:** nenhum

**Área de código:** rounds, economy (ouro por abate), ui (prévia da Onda)

**Status:** ready-for-agent

- [ ] Refazer a Onda mantém a Facção, a semente, o prêmio do Espólio e a posição no calendário; só muda o que o efeito pede
- [ ] Um Traço somado aparece na prévia e em todos os inimigos que já recebem Traços, menos no Chefe, como hoje
- [ ] A Onda tem no máximo 5 Traços, contando os permanentes; o limite vale numa função só, que também diz se ainda cabe um Traço e quais podem entrar
- [ ] O orçamento a mais segue as regras de sempre: teto de inimigos em campo e, acima dele, Força extra
- [ ] O multiplicador de ouro vale para o que os abates da Onda pagam naquele dia, aparece no total do Espólio e não muda o prêmio da opção escolhida
- [ ] A mudança vale só naquele dia: a Onda seguinte vem normal
- [ ] O sorteio de Traços do Espólio e da elite não muda de resultado para a mesma seed
- [ ] Cenários no `Sim`, com o efeito posto direto no registro: +30% de orçamento, 1 e 2 Traços a mais, Onda que já está no limite de 5, e ouro em triplo
- [ ] O texto da prévia com 5 Traços continua sem cobrir a Mão: conferir com a demo `crowded-notice`
