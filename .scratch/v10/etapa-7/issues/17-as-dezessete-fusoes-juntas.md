# 17: As 17 Fusões juntas

**What to build:** as cinco Lendárias novas convivem no mesmo Tabuleiro e no Códice, e quem já tinha um Perfil não perde nada.

**Blocked by:** 07 (Forja das ruínas), 08 (Torre do ermo), 09 (Renegados), 10 (Engenho de ossos), 11 (Irmandade de armas), 14 (Códice em 6 colunas)

**Bloqueio externo:** nenhum

**Área de código:** cards, meta, debug

**Status:** done

- [x] O catálogo tem 17 Fusões, conferido por um teste, na ordem da tabela do GDD (vai no fechamento da etapa, num commit só de documentos)
- [x] Um Perfil da v9 com Fusões descobertas é lido com as mesmas, a contagem vira X/17, e gravar e ler de novo mantém antigas e novas
- [x] Cenário no `Sim` com as cinco no mesmo Tabuleiro: uma Batalha inteira termina, cada Lote tem uma só Lendária, e o Ingrediente transformado continua contando pelo tipo original, como um Quartel dos Renegados que ainda completa uma Fileira
- [x] Demolir uma das Lendárias novas não a traz de volta na run
- [x] Uma construção transformada em cada Lendária nova mantém o Selo, e a Efêmera some, pela regra geral da etapa 1
- [x] Demo nova `new-legendaries`, com as cinco no Tabuleiro e nomes legíveis; a demo `codex` mostra os 17 espaços com os Ingredientes mais longos; as duas citadas no `CLAUDE.md` (a frase está em `.scratch/v10/demos/`; o `CLAUDE.md` é juntado no fim da v10)
- [x] GDD: a subseção "Fusões novas" sai do planejado, com tudo já na seção de cartas (vai no fechamento da etapa, num commit só de documentos)

## Notas

- As frases das demos `new-legendaries` e `codex` para o CLAUDE.md estão em `.scratch/v10/demos/`.
