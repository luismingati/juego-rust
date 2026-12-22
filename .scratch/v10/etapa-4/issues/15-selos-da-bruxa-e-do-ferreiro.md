# 15: Selos por Pacto: Bruxa e Ferreiro

**What to build:** dois visitantes põem um Selo em algo que já está no Tabuleiro.

**Blocked by:** 04 (Níveis de graça numa construção); 11 (Escolha do alvo, com o Esquadrão do Desertor)

**Bloqueio externo:** etapa 1, 10 (Gêmea em construções e Melhorias); etapa 1, 14 (Fincada)

**Encaixe:** etapa 1: a Melhoria e a construção no Lote guardam um Selo, e os efeitos de Dourada, Gêmea e Fincada funcionam nelas, com o ponto único que põe um Selo em conteúdo já jogado

**Área de código:** board, cards (Selos), rounds, ui

**Status:** done

- [x] **Bruxa, Pacto 1**: uma Melhoria sem Selo, à escolha no Tabuleiro, ganha o Selo Gêmea, e o castelo perde vida igual a 20% da vida máxima dele
- [x] O castelo nunca cai por isso: o Pacto só cabe se ele sobrar com vida. Só entram como alvo Melhorias que aceitam a Gêmea
- [x] **Ferreiro, Pacto 1**: paga 150 de ouro; o jogador escolhe uma construção sem Selo e depois o Selo: Dourada, Gêmea ou Fincada
- [x] A Fincada só é oferecida para construção abaixo do nível 3 e sobe o nível na hora, abrindo a escolha dele no lugar normal da fila
- [x] Os Selos dados aqui valem como os que vêm na carta, inclusive na Ficha e no Tabuleiro, e não mudam o ouro que a Demolição devolve
- [x] Os textos dos Selos na escolha são os mesmos da carta
- [x] Cenários no `Sim`: Melhoria com efeito em dobro e castelo ferido; cada Selo do Ferreiro com o efeito dele; Fincada no nível 1 que abre o Aprimoramento; Fincada que não aparece no nível 3
- [x] Testes puros: quando cada Pacto cabe, sem Melhoria livre, com castelo quase caindo e com 149 de ouro
- [ ] GDD: as duas ofertas vão para a tabela definitiva

## Notas

- O Reflexo da Bruxa só cabe se o castelo tiver mais de 20% da vida máxima.
- Uma Lendária não entra como alvo de nenhum dos dois Pactos.
- Depois de escolher a construção, a tela abre os Selos em cartas, com o mesmo texto da carta.
- O GDD e o glossário entram na passada de documentos do fim da etapa.
