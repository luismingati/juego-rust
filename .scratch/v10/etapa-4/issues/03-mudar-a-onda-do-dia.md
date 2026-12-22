# 03: A Onda do dia pode mudar no Planejamento

**What to build:** prefactor. Um efeito da run pode mudar a Onda do próprio dia, já escolhida: mais orçamento, Traços a mais e ouro multiplicado. O plano é refeito antes da Batalha, e a prévia mostra o resultado na hora. Hoje a Onda guarda só 2 Traços sorteados e descarta em silêncio o que passa disso, então é preciso abrir espaço até o limite de 5 contando os permanentes.

**Blocked by:** 02 (Registro de efeitos da run)

**Bloqueio externo:** nenhum

**Área de código:** rounds, economy (ouro por abate), ui (prévia da Onda)

**Status:** done

- [x] Refazer a Onda mantém a Facção, a semente, o prêmio do Espólio e a posição no calendário; só muda o que o efeito pede
- [x] Um Traço somado aparece na prévia e em todos os inimigos que já recebem Traços, menos no Chefe, como hoje
- [x] A Onda tem no máximo 5 Traços, contando os permanentes; o limite vale numa função só, que também diz se ainda cabe um Traço e quais podem entrar
- [x] O orçamento a mais segue as regras de sempre: teto de inimigos em campo e, acima dele, Força extra
- [x] O multiplicador de ouro vale para o que os abates da Onda pagam naquele dia, aparece no total do Espólio e não muda o prêmio da opção escolhida
- [x] A mudança vale só naquele dia: a Onda seguinte vem normal
- [x] O sorteio de Traços do Espólio e da elite não muda de resultado para a mesma seed
- [x] Cenários no `Sim`, com o efeito posto direto no registro: +30% de orçamento, 1 e 2 Traços a mais, Onda que já está no limite de 5, e ouro em triplo
- [x] O texto da prévia com 5 Traços continua sem cobrir a Mão: conferir com a demo `crowded-notice`

## Notas

- O orçamento, os Traços a mais e o ouro em dobro ou triplo são efeitos do registro da run, com prazo "nesta Batalha". A Onda do dia é refeita da mesma opção e da mesma semente, em `wave_of_the_day`.
- O GDD e o glossário entram na passada de documentos do fim da etapa.
