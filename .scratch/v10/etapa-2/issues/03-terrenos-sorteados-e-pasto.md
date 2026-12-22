# 03: Terrenos sorteados e o Pasto

**What to build:** cada expansão do Tabuleiro traz dois Lotes com Terreno, sorteados no começo da run. O jogador lê o efeito na Ficha, também com o Lote vazio, e o Pasto já funciona: +1 tropa no Esquadrão da construção que está nele.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** board, rounds, core (balanceamento)

**Status:** done

- [x] No começo da run, uma função pura sorteia os Terrenos das quatro expansões: dois Lotes por expansão, entre os que ela acrescenta, e de tipos diferentes entre si; são 8 no 5×5 e nenhum no 3×3 inicial
- [x] Dá para consultar os Terrenos da próxima expansão antes de comprá-la, e os que aparecem depois são exatamente esses
- [x] Vale para qualquer expansão: carta, prêmio de Facção e Relíquia que começa a run com o Tabuleiro maior
- [x] O Terreno fica na posição do Lote, separado do conteúdo: não anda com a construção movida ou trocada de lugar, e nunca some na run
- [x] A run nova sorteia de novo; a mesma seed dá os mesmos Terrenos
- [x] Qualquer construção ou Melhoria pode ocupar um Terreno, e um Lote vazio com Terreno continua livre para tudo o que conta Lotes vazios
- [x] Pasto: +1 tropa no Esquadrão, somada junto do Alojamento, antes do que dobra (a Cidadela dobra também essa tropa) e dentro do teto de tropas vivas; Torre, Mercado, Alojamento e Melhorias não ganham nada
- [x] A Ficha mostra o nome e o efeito do Terreno em Lote vazio, com construção e com Melhoria; no Pasto, a linha de Tropas cita a origem
- [x] Cenários no `Sim`: a primeira expansão revela dois Terrenos diferentes, já conhecidos antes; mover deixa o Terreno no lugar; o Pasto soma antes de a Cidadela dobrar; a Relíquia que expande já mostra os Terrenos dela
- [x] Testes puros do sorteio em muitas seeds, com número, posição e tipos
- [ ] GDD: regras gerais dos Terrenos e o Pasto saem da seção 12 e vão para a do Tabuleiro; "Terreno" sai de "Planejado" no glossário _(documentos: feitos de uma vez no fim da etapa)_

Bosque e Veio de ouro já são sorteados aqui, mas só passam a ter efeito no ticket 04. O sorteio novo muda a sequência aleatória: testes com seed fixa podem precisar de seed nova.

## Notas

- O sorteio usa um ramo próprio do gerador da run (`GameRng::forked`), derivado do estado dele sem avançá-lo. A mesma seed dá os mesmos Terrenos, e as Mãos e Ondas das seeds antigas não mudam.
- A Ficha escreve o efeito também para quem não aproveita o Terreno; a linha de bônus recebido só aparece para quem aproveita.
