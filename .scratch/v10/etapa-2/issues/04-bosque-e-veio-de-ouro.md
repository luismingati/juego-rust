# 04: Bosque e Veio de ouro

**What to build:** os outros dois Terrenos ganham efeito. O Bosque aumenta o alcance de arqueiros e Torres em 20%, e o Veio de ouro paga 50% a mais nos abates da construção e na renda do Mercado.

**Blocked by:** 03 (Terrenos sorteados e o Pasto)

**Bloqueio externo:** nenhum

**Área de código:** board, economy, units

**Status:** ready-for-agent

- [ ] Bosque: +20% de alcance para Arquearia e Torre, na soma do Farol; a Grande obra não o aumenta
- [ ] Veio nos abates: +50% sobre tudo o que o abate daquela construção paga, já com Decretos, Tesouraria, Aprimoramentos, Especialização e prêmios; vale para Esquadrão e Torre, pelo Lote que leva o crédito do abate
- [ ] O Veio não perde ouro em abates de 1: a fração que sobra fica guardada por construção e entra nos abates seguintes, para a soma dar +50% de verdade; a sobra zera na run nova
- [ ] Com a Onda Miserável, o Veio não paga nada, e o que já não paga (reforços de Chefe) continua sem pagar
- [ ] Veio no Mercado: +50% da renda daquele Mercado, já com o nível (o de luta, quando ele existir) e o Aprimoramento, arredondada para o inteiro mais próximo (metade para cima)
- [ ] O ouro extra aparece no número que sobe do inimigo, na soma do dia e no Espólio
- [ ] Construções que não aproveitam o Terreno não ganham nada nem mostram linha de efeito recebido na Ficha; as que aproveitam citam "Bosque" ou "Veio de ouro" como origem
- [ ] Cenários no `Sim`: um arqueiro e uma Torre no Bosque acertam um inimigo fora do alcance normal; dois abates de 1 de ouro no Veio pagam 3; o Veio paga nada com a Onda Miserável; o Mercado no Veio rende mais; mover a construção tira o bônus
- [ ] Testes puros da fração guardada e do arredondamento
- [ ] GDD: Bosque e Veio passam para a forma definitiva, com a regra da fração
