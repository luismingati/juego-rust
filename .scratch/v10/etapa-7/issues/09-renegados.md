# 09: Renegados

**What to build:** uma Lendária feita com Quartel nv 3 + Vira-casaca. Todo inimigo morto pelos guerreiros do Quartel transformado volta lutando do lado do jogador.

**Blocked by:** 02 (Catálogo de Fusões pronto para crescer)

**Bloqueio externo:** etapa 3, 08 (Vira-casaca e os convertidos)

**Encaixe:** etapa 3: o Decreto Vira-casaca com a conversão completa (convertido ligado ao Lote que o converteu, as 50 vagas próprias e a aparência)

**Área de código:** cards, board, units

**Status:** done

- [x] Com os Ingredientes reunidos, a carta vem como carta a mais na Mão seguinte, com o preço e as regras das outras Lendárias, e jogá-la transforma o Lote; cenário no `Sim`
- [x] Dica, revelação, tom roxo, fita com o nome e chave no Perfil funcionam para ela; a dica cobre todos os Ingredientes que são carta
- [x] Cada abate de um guerreiro deste Quartel converte o inimigo, com as regras do convertido da Vira-casaca: metade da vida, sem Traços nem Papel, e o Chefe não é convertido
- [x] O abate feito por um convertido não converte pelos Renegados, mas conta para o Esquadrão e pode ser a conversão da Vira-casaca
- [x] O mesmo inimigo nunca volta duas vezes, mesmo quando Renegados e Vira-casaca valem no mesmo abate
- [x] As 50 vagas são as mesmas da Vira-casaca; com elas cheias, a conversão se perde
- [x] O efeito continua se a Vira-casaca deixar de estar ativa depois da Fusão
- [x] Cenários no `Sim`: um inimigo morto por um guerreiro volta como aliado; o morto por esse aliado não volta por eles; o décimo abate do Esquadrão, feito por um convertido, converte pela Vira-casaca; com 50 vivos, nada nasce; outro Quartel não converte
- [x] A Batalha acaba normalmente quando só sobram convertidos
- [x] GDD: a linha na tabela de Fusões e as regras dela na forma definitiva (vai no fechamento da etapa, num commit só de documentos)

## Notas

- Só o golpe direto de um guerreiro converte: morte por explosão, fogo ou Golpe de misericórdia conta para o Esquadrão, mas não converte pelos Renegados.
- A Ficha do Quartel mostra "Convertidos todo abate Renegados".
