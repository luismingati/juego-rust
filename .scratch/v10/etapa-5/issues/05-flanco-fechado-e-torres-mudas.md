# 05: Embargos Flanco fechado e Torres mudas

**What to build:** dois Embargos que tiram construções da luta. Em Flanco fechado, a coluna leste do Tabuleiro não gera Esquadrão nem atira. Em Torres mudas, nenhuma Torre atira. No dia, o Tabuleiro mostra apagado o que não vai lutar.

**Blocked by:** 03 (Embargo anunciado, com Portões fechados)

**Bloqueio externo:** nenhum

**Encaixe:** A etapa 1 também mexe na formação dos Esquadrões, no ticket do teto de tropas: quem vier depois ajusta a junção

**Área de código:** board (Esquadrões, Ficha, view do Tabuleiro), buildings (Torres), rounds, debug

**Status:** done

- [x] Uma função pura recebe o Tabuleiro e o Embargo do dia e diz, para cada construção, se ela luta com força total ou não luta. O tipo do resultado já aceita um valor intermediário, que o ticket 06 usa
- [x] A formação dos Esquadrões, o disparo das Torres e a marca do Tabuleiro leem essa mesma função
- [x] Flanco fechado só sai se houver construção de tropa (Monastério incluído) ou Torre na coluna leste no dia do anúncio; Torres mudas, só se houver uma Torre
- [x] No Flanco fechado, a coluna leste é a do Tabuleiro na hora da Batalha, mesmo que ele tenha crescido depois do anúncio
- [x] Mover uma construção para fora da coluna leste a faz lutar: a preparação vale
- [x] Melhorias e Alojamentos da coluna leste continuam afetando os outros Lotes, e o Mercado continua rendendo
- [x] A Torre calada também não atira como Bastilha nem com as Especializações e Doutrinas dela. O Torreão do Castelo é Obra e continua atirando
- [x] No Planejamento e na Batalha do dia, o que não luta aparece apagado no Tabuleiro, e a Ficha diz o motivo. Mover uma construção no Planejamento atualiza a marca na hora
- [x] A marca some no dia seguinte
- [x] A demo `embargo` mostra uma Batalha com Flanco fechado e o Tabuleiro marcado
- [x] Cenários no `Sim`: cada Embargo cala o que deve no dia e volta ao normal no seguinte; uma construção movida a tempo luta
- [x] Testes puros dos dois Embargos possíveis e de quem luta
- [x] GDD: as duas linhas vão para a tabela definitiva de Embargos. A demo entra no `CLAUDE.md` _(a frase está em `.scratch/v10/demos/`; o coordenador a junta ao `CLAUDE.md`)_

## Notas

- Uma construção que não luta também não manda o que é da tropa ou da Torre dela: o calor da Fornalha, a Brasa, o Pavio e o alarme. O resto do Tabuleiro (Melhorias, Alojamentos, Mercado) segue igual.
