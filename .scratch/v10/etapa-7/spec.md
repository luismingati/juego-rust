# Spec v10, etapa 7: Fusões novas, Códice e Obras de segundo grau

**Status:** ready-for-agent

**Precisa de:** etapa 1 (Selos, cartas de Demolição e teto de tropas), etapa 2 (Plantas) e etapa 3 (cartas de Facção e convertidos).

## Problem Statement

- **As cartas novas não se cruzam com as Fusões.** Facção, Demolição e Planta entraram na run, mas nenhuma leva a uma Lendária.
- **No Reinado, sobra ouro.** Na gulosa, o ouro guardado médio passa de 35 no dia 30 a mais de 13 mil no dia 40, e não há onde gastar.

## Solution

1. **Cinco Fusões novas**, com cartas de Facção, cartas de Demolição e uma Planta formada como Ingredientes. O Códice passa a 17.
2. **Quatro Obras de segundo grau**, compradas só no Reinado e sem limite.

As regras estão em "Fusões novas" e "Obras de segundo grau", na seção 12 do `docs/GDD.md`.

## User Stories

### Fusões

1. Como jogador, quero cinco Lendárias novas, para as cartas desta versão também terem segredos.
2. Como jogador, quero os Renegados, para um Quartel virar uma fábrica de aliados.
3. Como jogador, quero a Torre do ermo, para um Tabuleiro quase vazio ser uma build.
4. Como jogador, quero o Engenho de ossos, para a Moenda servir ao exército inteiro em volta dela.
5. Como jogador, quero a Forja das ruínas, para cada Demolição multiplicar o meu dano.
6. Como jogador, quero a Irmandade de armas, para uma Fileira inteira lutar no nível da maior.
7. Como jogador, quero escolher qual construção da Fileira se transforma.
8. Como jogador, quero o brilho roxo na carta de Facção que falta, na Mão e no Espólio, para escolher o inimigo pela Fusão.
9. Como jogador, quero o contorno roxo na prévia da Fileira que completa uma Fusão.
10. Como jogador, quero ver a Lendária apagada, com o motivo, se eu desfizer a Fileira.
11. Como jogador, quero que uma Fusão já descoberta mostre o nome na dica, como as antigas.
12. Como jogador, quero ver as 17 Fusões no Códice sem rolar a tela.
13. Como jogador com Perfil antigo, quero manter as que descobri.

### Obras

14. Como jogador no Reinado, quero gastar o ouro que sobra em algo que melhora o exército.
15. Como jogador, quero que cada compra multiplique, para o ouro continuar valendo dias depois.
16. Como jogador, quero a Casa dos selos, para pôr o Selo certo na carta certa.
17. Como jogador, quero a Chancelaria, para comprar um Decreto por dia.
18. Como jogador, quero ver antes da Vitória as Obras que me esperam, com "Abre no Reinado".
19. Como jogador, quero cada Obra nova ao lado da que a abre, para entender o caminho.
20. Como jogador, quero ver na Ficha quanto Ameias e Armaria multiplicam.

### Bot

21. Como desenvolvedor, quero que o bot compre as Obras novas, para medir o ouro parado.
22. Como desenvolvedor, quero no relatório as compras de cada Obra e a chegada de cada Fusão nova.

## Implementation Decisions

### Fusões

- O Ingrediente já aceita construção, Melhoria, Decreto, Poder e Doutrina. Ganha só um caso novo: Planta formada. As cartas de Facção e de Demolição entram pelo tipo que já têm.
- A verificação de Ingredientes passa a ler as Plantas, pela mesma função pura da etapa 2.
- **Renegados**: usa a conversão da etapa 3, com o mesmo limite de 50. O abate feito por um convertido não converte pelos Renegados, mas conta para a Vira-casaca do Esquadrão.
- **Torre do ermo**: um multiplicador por Lote vazio, na camada dos multiplicadores, lido do Tabuleiro na hora.
- **Engenho de ossos**: leva o acumulado da Moenda para as tropas na Cruz, mantendo o das Torres.
- **Forja das ruínas**: um multiplicador próprio que cresce 10 pontos por Demolição, contado a partir do número de Demolições da run. Demolições feitas antes da Fusão contam.
- **Irmandade de armas**: usa o nível de luta da Guarnição. Quando uma construção recebe os dois, vale o maior.
- O Lote transformado mantém o Selo, pela regra da etapa 1.
- **Demolir uma Lendária**: ela não volta na run, e as outras Fusões que usavam o Ingrediente seguem a regra normal.
- **Dicas**: as duas formas de hoje (brilho antes da descoberta, nome depois) valem para a carta de Facção na Mão, para o conjunto no Espólio e para a prévia da Planta.
- **Códice**: 6 colunas por 3 fileiras. Cada espaço mostra nome e Ingredientes; o efeito aparece ao passar o mouse ou tocar. As chaves novas do Perfil são lidas como as antigas.

### Obras de segundo grau

- Entram na lista de Obras com duas condições novas: estar no Reinado e ter comprado a Obra que as abre. A recusa diz qual falta.
- O preço por compra usa a mesma conta das Obras atuais, e o Pacto da próxima Obra em dobro vale para elas.
- **Ameias e Armaria** entram na camada dos multiplicadores, para tropas, Torres e Torreão, conforme a tabela.
- **Casa dos selos** pede uma carta da Reserva e um Selo entre os que cabem. O ouro só é cobrado ao confirmar. O Selo novo substitui o antigo e muda o preço da carta.
- **Chancelaria** usa a tela de escolha de Decreto, na hora, e trava o Planejamento até a resposta. Uma vez por dia.

### Bot, capturas e documentação

- A gulosa e a poupadora compram, depois das Obras atuais, a mais barata que couber. Na Casa dos selos, põem Gêmea na carta mais cara da Reserva; sem carta possível, pulam. A aleatória sorteia entre as compras válidas.
- Demos novas: `new-legendaries` (as cinco no Tabuleiro), `row-hint` (prévia com contorno roxo), `codex` (17 espaços, com descobertas e silhuetas) e `reign-works` (painel do Castelo no Reinado). A demo `works` mostra as Obras novas apagadas.
- Cada ticket move a sua parte do GDD e do glossário para a forma definitiva.

## Testing Decisions

- **Um bom teste** verifica o que se vê no jogo ou o resultado de uma regra pura.
- **Cenários no `Sim`**:
  - reunir os Ingredientes de cada Fusão nova traz a Lendária na Mão seguinte, e jogá-la transforma o Lote;
  - desfazer a Fileira com a Lendária na Mão recusa a jogada, e refazer libera;
  - um inimigo morto por um guerreiro dos Renegados volta como aliado, e o morto por esse aliado não volta por eles;
  - construir num Lote vazio diminui o dano da Torre do ermo;
  - dez Demolições dobram o dano da Forja das ruínas, inclusive as feitas antes dela;
  - a Irmandade perde o efeito quando a Fileira se desfaz;
  - as Obras novas são recusadas antes da Vitória e sem a Obra que as abre;
  - duas Ameias multiplicam a vida das tropas por 1,21;
  - a Casa dos selos troca o Selo da carta na Reserva;
  - a Chancelaria abre três Decretos, nenhum de Facção, e recusa a segunda compra do dia.
- **Funções puras**: Ingredientes com Planta, dicas, condições e preços das Obras, leitura do Perfil com as chaves novas.
- **Testes atuais** que fixam 12 Fusões mudam para 17.
- **Prior art**: os testes de Fusões, dicas, Códice, Obras e Arsenal.

## Out of Scope

- Selo, Terreno e Traçado régio como Ingredientes.
- Outras Plantas como Ingrediente.
- Obras depois do segundo grau.

## Further Notes

- **Ordem sugerida**: Planta como Ingrediente com a Irmandade de armas; as outras quatro Lendárias; dicas; Códice; Ameias e Armaria; Casa dos selos e Chancelaria; bot; medição.
- **Reinado sem teto**: Forja das ruínas, Torre do ermo, Ameias e Armaria não têm teto, pelo [ADR 0002](../../../docs/adr/0002-multiplicadores-sem-teto.md). Se mais de 10% das runs vencedoras passarem do dia 50, sobem primeiro os preços e depois as Ondas do Reinado.
- **Medição e duração**: a tabela "Dificuldade" do GDD, o ouro parado por dia no Reinado comparado com a v9 e uma run cronometrada por uma pessoa.
- **Decisões tomadas nesta spec, fora do grilling**: Demolições anteriores contam para a Forja das ruínas; entre Guarnição e Irmandade, vale o maior nível; a escolha do bot na Casa dos selos.
