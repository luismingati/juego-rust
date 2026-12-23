# 08: Torre do ermo

**What to build:** uma Lendária feita com Torre nv 3 + Clareira. A Torre transformada causa ×1,15 de dano para cada Lote vazio do Tabuleiro inteiro.

**Blocked by:** 01 (Multiplicadores de vida e de mais fontes), 02 (Catálogo de Fusões pronto para crescer)

**Bloqueio externo:** etapa 3, 05 (Milícia e Clareira)

**Encaixe:** etapa 3: o Decreto de Facção Clareira no catálogo, com o efeito dele

**Área de código:** cards, board

**Status:** done

- [x] Com os Ingredientes reunidos, a carta vem como carta a mais na Mão seguinte, com o preço e as regras das outras Lendárias, e jogá-la transforma o Lote; cenário no `Sim`
- [x] Dica, revelação, tom roxo, fita com o nome e chave no Perfil funcionam para ela; a dica cobre todos os Ingredientes que são carta
- [x] O dano é multiplicado por 1,15 elevado ao número de Lotes sem nada do Tabuleiro, sem teto; a borda não conta
- [x] Entra na camada dos multiplicadores, só na própria Torre, e se combina com a Clareira, que fica na soma
- [x] O número é lido do Tabuleiro na hora: jogar, mover, demolir e expandir mudam o dano
- [x] A Ficha da Torre mostra o multiplicador, o número de Lotes vazios e a origem
- [x] Cenários no `Sim`: construir num Lote vazio diminui o dano da Torre; expandir aumenta; outra Torre não muda
- [x] GDD: a linha na tabela de Fusões e as regras dela na forma definitiva (vai no fechamento da etapa, num commit só de documentos)

## Notas

- A Ficha mostra "Torre do ermo ×N (Lotes vazios)" na linha do multiplicador, em que N é o número de Lotes vazios.
