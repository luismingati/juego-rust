# 17: Integração com Selos e cartas de Facção

**What to build:** as regras de Casa e as Provações passam a valer junto com os Selos, a Demolição e as cartas de Facção.

**Blocked by:** 05: Regras alternativas do Ferro e da Moeda; 07: Cartas exclusivas: Mesada e Procissão; 08: Provações: Inflação e Mão única; 09: Provação: Sem lei; 11: Provação: Terra arrasada

**Bloqueio externo:** etapa 1, 08 (Selo na carta, no Lote e na Ficha); etapa 1, 13 (Efêmera); etapa 1, 14 (Fincada); etapa 3, 04 (O conjunto da Facção na carta do Espólio); etapa 3, 08 (Vira-casaca e os convertidos)

**Encaixe:** etapa 1: carta com Selo, função única de preço, Fincada, Efêmera e registro do ouro pago; etapa 3: cartas de Facção na Mão, conjunto na Tela do Espólio e tropas convertidas

**Área de código:** cards, board, economy, rounds (Espólio), ui

**Status:** done

- [x] O preço segue sempre a ordem Casa, Selo, Mesada e Inflação; um teste de tabela cobre as combinações, e a Mão mostra o resultado
- [x] Com Inflação, a Gêmea e a Arrendada não multiplicam o aumento
- [x] Com Sem lei, a carta de Facção que é Decreto nunca é entregue; no Espólio, ela fica apagada com o motivo, e a chance da opção não promete carta quando não sobra nenhuma útil (caso da Facção Vermelha)
- [x] Com Sem lei, "carta útil" exclui os Decretos, e o ciclo do conjunto recomeça sem esperar por eles
- [x] Com Mão única, a carta de Facção jogada conta no limite do dia
- [x] Terra arrasada: a Efêmera que some naquele Espólio sai antes da conta; a Fincada também perde nível; o ouro pago registrado para a Demolição não muda
- [x] Moeda sem Juros: a Dourada e a Pensão continuam pagando; os abates dos convertidos pagam em dobro como os outros
- [x] Procissão conta só monges do jogador vivos, também os convertidos
- [ ] Cenários no `Sim` para cada item acima; GDD com as combinações que o jogador precisa saber

## Notas

A carta barrada no Espólio mostra o motivo entre parênteses ("Sem lei"). A Facção sem carta possível mostra "Carta da Facção: nenhuma", também quando está em Guerra.
