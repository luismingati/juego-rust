# 04: Bosque e Veio de ouro

**What to build:** os outros dois Terrenos ganham efeito. O Bosque aumenta o alcance de arqueiros e Torres em 20%, e o Veio de ouro paga 50% a mais nos abates da construção e na renda do Mercado.

**Blocked by:** 03 (Terrenos sorteados e o Pasto)

**Bloqueio externo:** nenhum

**Área de código:** board, economy, units

**Status:** done

- [x] Bosque: +20% de alcance para Arquearia e Torre, na soma do Farol; a Grande obra não o aumenta
- [x] Veio nos abates: +50% sobre tudo o que o abate daquela construção paga, já com Decretos, Tesouraria, Aprimoramentos, Especialização e prêmios; vale para Esquadrão e Torre, pelo Lote que leva o crédito do abate
- [x] O Veio não perde ouro em abates de 1: a fração que sobra fica guardada por construção e entra nos abates seguintes, para a soma dar +50% de verdade; a sobra zera na run nova
- [x] Com a Onda Miserável, o Veio não paga nada, e o que já não paga (reforços de Chefe) continua sem pagar
- [x] Veio no Mercado: +50% da renda daquele Mercado, já com o nível (o de luta, quando ele existir) e o Aprimoramento, arredondada para o inteiro mais próximo (metade para cima)
- [x] O ouro extra aparece no número que sobe do inimigo, na soma do dia e no Espólio
- [x] Construções que não aproveitam o Terreno não ganham nada nem mostram linha de efeito recebido na Ficha; as que aproveitam citam "Bosque" ou "Veio de ouro" como origem
- [x] Cenários no `Sim`: um arqueiro e uma Torre no Bosque acertam um inimigo fora do alcance normal; dois abates de 1 de ouro no Veio pagam 3; o Veio paga nada com a Onda Miserável; o Mercado no Veio rende mais; mover a construção tira o bônus
- [x] Testes puros da fração guardada e do arredondamento
- [ ] GDD: Bosque e Veio passam para a forma definitiva, com a regra da fração _(documentos: feitos de uma vez no fim da etapa)_

## Notas

- A fração do Veio fica guardada pelo Lote do Veio, em centésimos. É sempre menos de 1 de ouro, e uma construção nova no mesmo Lote a herda.
- O Monastério também aproveita o Veio, nos abates que levam o crédito dele (Morte explosiva). Só o Alojamento não aproveita.
