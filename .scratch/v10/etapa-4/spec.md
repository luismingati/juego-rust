# Spec v10, etapa 4: Audiência

**Status:** ready-for-agent

**Precisa de:** etapa 1 (Selos e Demolição) e etapa 3 (cartas de Facção e o atraso do calendário).

## Problem Statement

- **Entre as Batalhas, o Planejamento é sempre igual.** O jogador compra, posiciona e luta. Nada fora do combate interrompe a run com uma proposta.
- **Falta troca com custo de verdade.** Quase toda escolha do jogo é entre coisas boas.

## Solution

1. **Audiência**: em alguns dias, um visitante oferece dois Pactos. O jogador aceita um ou recusa.
2. **Ordem única das escolhas**: com mais escolhas no mesmo dia, a fila passa a ter uma ordem fixa e clara.

As regras e a tabela dos dez visitantes estão em "Audiência" e "Calendário da run", na seção 12 do `docs/GDD.md`.

## User Stories

1. Como jogador, quero receber um visitante nas rodadas 3, 8 e 13, para a run ter momentos próprios.
2. Como jogador, quero que as Audiências continuem no Reinado, para ele não virar rotina.
3. Como jogador, quero ver os dois Pactos inteiros, com ganho e custo, antes de escolher.
4. Como jogador, quero recusar sem pagar nada, para um Pacto nunca ser um castigo.
5. Como jogador, quero que só apareçam Pactos que posso cumprir.
6. Como jogador, quero que o visitante não se repita na run, para cada um ser um acontecimento.
7. Como jogador, quero ver a Onda do dia e o meu Tabuleiro antes de responder, para medir o risco.
8. Como jogador, quero que a Audiência não caia em dia de Chefe, revanche ou recompensa, para não empilhar decisões.
9. Como jogador, quero ver por quanto tempo um Pacto ainda vale, para planejar.
10. Como jogador com a Bruxa, quero escolher a Melhoria que ganha o Selo Gêmea.
11. Como jogador com o Mercador, quero 2 Raras na próxima Mão, para uma compra grande planejada.
12. Como jogador com o Agiota, quero trocar Juros por ouro já, ou todo o ouro por um teto maior para sempre.
13. Como jogador com o Mestre de obras, quero ver qual construção cai antes de aceitar.
14. Como jogador com o Desertor, quero reforçar um Esquadrão para sempre, aceitando uma Onda mais difícil.
15. Como jogador com a Abadessa, quero curar o castelo inteiro num aperto.
16. Como jogador com o Ferreiro, quero escolher a construção e o Selo que ela ganha.
17. Como jogador com o Arauto, quero apostar numa Onda com mais Traços e ouro em triplo.
18. Como jogador com a Vidente, quero ver os Lotes marcados antes de aceitar e a marca no Tabuleiro depois.
19. Como jogador com o Embaixador, quero tirar uma Facção da run ou declarar guerra a ela.
20. Como jogador, quero responder a uma escolha de cada vez, sempre na mesma ordem.
21. Como jogador, quero saber o que cada escolha pendente bloqueia.
22. Como desenvolvedor, quero no relatório a taxa de escolha de cada Pacto.
23. Como desenvolvedor, quero forçar um Pacto no bot, para medir o que as políticas recusam.

## Implementation Decisions

### Fila de escolhas

- A fila atual tem Traço permanente, Decreto, Aprimoramento, Especialização e Doutrina. A Audiência entra antes do Traço permanente. O Presságio (etapa 6) e a Arca (etapa 5) entram depois na mesma fila.
- As escolhas até o Decreto bloqueiam qualquer ordem do Planejamento, como hoje. As três da construção só bloqueiam o "Batalhar".
- A Audiência tem um ou dois passos: o Pacto e, quando ele pede, o alvo (construção, Melhoria, Esquadrão, Selo, Facção, Traço ou Decreto). Dá para voltar do alvo ao Pacto antes de confirmar.
- Quem aceita um Pacto que dá uma escolha de construção resolve essa escolha no lugar normal dela na fila.

### Quando abre

- Uma função pura recebe a rodada, o calendário com atraso, a história dos Chefes e as Audiências já feitas, e diz se há uma hoje. A que cai em dia ocupado espera o primeiro dia livre; duas vencidas viram uma.
- O atraso do Segundo amanhecer só empurra Audiências ainda não abertas.

### Visitantes e Pactos

- O visitante, os dois Pactos e tudo o que é sorteado neles (Lotes da Vidente, construção que cai) são sorteados ao abrir, e a tela mostra tudo antes da resposta.
- Uma função pura diz se cada Pacto cabe no estado atual da run. Visitante sem nenhum Pacto possível não entra no sorteio e continua disponível.
- **Efeitos com prazo ou permanentes** ficam num registro único da run, com o prazo quando há: preço da troca de Mão, Juros suspensos, teto de Juros, preço da próxima Obra, usos de Poder, cura dos monges, atributos das tropas, mudanças na Onda do dia e a relação com cada Facção. Cada sistema consulta esse registro pelo mesmo caminho em que já consulta as Relíquias.
- Um Pacto que muda a Onda do dia refaz o plano dela antes da Batalha, com o limite de 5 Traços. A prévia mostra o resultado.
- **Selo, Demolição e carta de Facção** usam os pontos únicos das etapas 1 e 3. Nenhum Pacto dá Decreto de Facção.
- **Vidente**: a marca fica no Lote e age no Planejamento em que o calendário chega ao dia 10. O dobro de tropas fica na construção.
- **Desertor**: as 2 tropas a mais ficam na construção, somam junto do Alojamento e acompanham a mudança de Lote.
- **Embaixador**: a Paz tira a Facção das opções do Espólio, e a Guerra soma um Traço na opção dela, com a faixa na carta. A Guerra garante a carta do conjunto se a Onda for eliminada.

### Bot

- A aleatória sorteia entre os dois Pactos e a recusa, e também o alvo. A gulosa e a poupadora recusam.
- **Opção de forçar**: o comando ganha um argumento com o Pacto. O visitante dele vem na primeira Audiência em que o Pacto cabe, e a política aceita. O relatório compara a vitória com a da mesma política sem forçar, nas mesmas seeds, e conta em quantas runs o Pacto aconteceu.
- O argumento já nasce pronto para receber Presságio e Provação.

### Capturas e documentação

- Demos novas: `audience` (os dois Pactos mais longos), `audience-target` (escolha do alvo), `seer-marks` (marcas no Tabuleiro) e `war` (Espólio com a faixa de Guerra).
- Cada ticket move a sua parte do GDD e do glossário para a forma definitiva.

## Testing Decisions

- **Um bom teste** verifica o que se vê no jogo ou o resultado de uma regra pura.
- **Cenários no `Sim`**:
  - a Audiência abre nas rodadas 3, 8 e 13, bloqueia o Planejamento e libera ao recusar, sem mudar nada;
  - com revanche no dia 18, ela espera; com duas vencidas, abre uma;
  - depois do Segundo amanhecer, a Audiência do dia 13 abre no 14;
  - um cenário por Pacto mostra ganho e custo, incluindo os que acabam no prazo;
  - a marca da Vidente num Lote vazio se perde;
  - com a Paz, o Espólio traz duas opções; com a Guerra, a opção daquela Facção tem um Traço a mais;
  - o Mestre de obras nunca derruba uma Fincada e alimenta o Espólio das ruínas;
  - o Selo dado pelo Ferreiro abre a escolha do nível quando é Fincada;
- **Funções puras**: a ordem da fila com tudo pendente ao mesmo tempo, quando abre, quais Pactos cabem, sorteio sem repetição, prazos.
- **Bot**: forçar um Pacto o aceita quando ele cabe, e a mesma seed dá a mesma run.
- **Prior art**: os testes da escolha de Traço permanente e de Decreto, da fila de escolhas, do calendário e da política do bot.

## Out of Scope

- Visitantes que voltam com história própria.
- Negociar o Pacto.
- Embargo, Arca e Presságio.

## Further Notes

- **Ordem sugerida**: fila, abertura e tela com o Mercador; os visitantes de efeito imediato; os de prazo; Mestre de obras e Ferreiro; Vidente; Arauto e Embaixador; bot com a opção de forçar; medição.
- **Volume**: são 20 Pactos. Cabem melhor em vários tickets, dois ou três visitantes por vez.
- **Duração**: é a etapa que mais alonga a run. Se a run cronometrada passar de 25 min, sai a Audiência do dia 13.
- **Medição**: a da tabela "Dificuldade" do GDD, mais 200 runs da gulosa por Pacto forçado. Diferença acima de 15 pontos vira ajuste.
- **Decisão tomada nesta spec, fora do grilling**: dá para voltar do alvo ao Pacto antes de confirmar.
