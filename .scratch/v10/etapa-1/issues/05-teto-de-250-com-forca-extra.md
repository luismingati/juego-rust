# 05: Teto de 250 tropas com Força extra

**What to build:** o teto de tropas vivas passa de 80 para 250, e o que não cabe vira Força extra: 500 tropas pedidas entram como 250 com o dobro de vida, dano e cura. A ordem dos Lotes deixa de decidir quem perde tropa.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** board (Esquadrões), units, debug (demo `horde`)

**Status:** done

- [x] Uma função pura recebe os tamanhos pedidos e o teto e devolve tamanho e Força extra de cada Esquadrão: corte na mesma proporção, ao menos 1 tropa cada, soma dentro do teto
- [x] A Força extra de cada Esquadrão é o pedido dividido pelo que entrou; abaixo do teto, é 1 e nada muda
- [x] Testes puros: 500 pedidas; proporções que não fecham em inteiros; muitos Esquadrões pequenos ao lado de um enorme; trocar a ordem não muda o que cada um recebe, salvo o desempate de uma tropa entre iguais
- [x] A Força extra multiplica vida, dano e cura depois de todas as outras camadas, inclusive a regeneração, que é um valor fixo por tropa. O que é fração da vida ou do dano não é multiplicado duas vezes
- [x] O teto é um número do `Balance`. A Ficha continua mostrando o tamanho que entra de fato
- [x] Quem volta pelo Cemitério ou pela Legião dos Mártires reocupa o próprio lugar com a mesma Força extra. Hoje a tropa revive no lugar, então o cenário protege a regra
- [x] Cenários no `Sim`: com 500 pedidas entram 250, com o dobro de vida, dano e cura; a Cidadela respeita o teto; a tropa que volta mantém a Força extra
- [x] Os testes que fixam 80 tropas ou a perda do excedente mudam junto
- [x] A demo `horde` passa a pôr em campo 250 tropas, com a Força extra de 500, contra os 250 inimigos. Hoje ela cria 500 tropas avulsas, que não passam pelo teto; o teste de duração dela acompanha
- [x] O teto e a Força extra das tropas vão para a seção definitiva do GDD, junto da descrição da `horde` no `CLAUDE.md`. As 50 vagas dos convertidos continuam na seção 12

## Notas

- A Força extra multiplica a regeneração, mas não os valores fixos do fogo, da Catedral e dos Mártires, que são por área e não por tropa.
- O GDD e o CLAUDE.md entram no lote de documentação do fim da etapa.
