# 05: Regras alternativas do Ferro e da Moeda

**What to build:** com a regra alternativa do Ferro, Quartel e Lançaria custam metade, e Arquearia e Monastério custam o dobro. Com a da Moeda, os abates pagam ouro em dobro e não há Juros, e tudo o que só serve para Juros sai do caminho do jogador.

**Blocked by:** 01: A run guarda Casa, regra e Provação; 02: Preço e sorteio de cartas seguem as regras da run

**Bloqueio externo:** nenhum

**Encaixe:** A parte dos Pactos do Agiota está no ticket 18

**Área de código:** meta (Relíquias no Conselho), economy, cards, board (Aprimoramento), ui (ouro, Espólio)

**Status:** done

- [x] Ferro: o preço muda nas quatro cartas, também na Reserva e ao subir o nível com carta; níveis pagos em ouro não mudam; as tropas não ganham o bônus de vida da regra original
- [x] O arredondamento do preço é o mesmo do Selo de metade do preço (para cima, se a etapa 1 ainda não tiver definido)
- [x] A Mão mostra o preço da Casa, e o bot ordena por ele
- [x] Moeda: o ouro dos abates dobra, multiplicando os outros bônus de ouro por abate; a Onda Miserável continua pagando zero
- [x] Moeda: os Juros são zero em qualquer caso; a barra de ouro e o Espólio não mostram Juros nem teto; a penalidade de dano da regra original não vale
- [x] Usura e Banco real não saem em nenhum sorteio, nem no Decreto de prêmio, nas 3 opções pós-elite e no Selo Real; um teste passa por cem Mãos
- [x] A Bolsa do Usurário e o Pacto do Avarento aparecem apagados no Conselho, com o motivo, e não podem ser equipados; se já estavam, saem da run e liberam o Espaço, e a renda fixa volta com a saída do Pacto do Avarento
- [x] Voltar para a regra original deixa equipar as duas de novo; olhar a alternativa não apaga o que o Perfil lembra como último equipado
- [x] O Cofre real do Mercado aparece apagado na escolha de Aprimoramento, com o motivo, e a ordem de escolhê-lo é recusada; a outra opção continua valendo, e o bot nunca fica preso
- [x] Um cenário no `Sim` por Casa mostra o efeito e a falta da regra original; na Moeda, o Espólio não paga Juros com ouro guardado
- [x] GDD: as duas regras e as exceções da Moeda passam para a seção definitiva

## Notas

- O arredondamento do preço é o do Selo (`PriceShare`, para cima).
- O dobro dos abates entra em `KillGold::pay`, então vale também para o ouro extra de Especializações e Melhorias; a Onda Miserável continua em zero.
- Sem Juros, nem o Tesouro do rei paga; a linha Juros some do Espólio e a barra mostra só o ouro.
