# Spec v10, etapa 6: Presságios

**Status:** ready-for-agent

**Precisa de:** etapa 2 (Reino pequeno desliga os Terrenos) e etapa 4 (fila, dia do Pacto e opção de forçar do bot).

## Problem Statement

- **Toda run começa igual.** A Casa e as Relíquias mudam os números, mas as regras são sempre as mesmas.
- **O jogador escolhe o plano cedo demais ou tarde demais.** Falta algo no primeiro dia que empurre a run para um lado.

## Solution

No dia 1, o jogador escolhe 1 entre 3 Presságios, que mudam uma regra da run inteira, ou recusa. Cinco já vêm liberados e três abrem com marcos do Perfil.

As regras e a tabela dos oito estão em "Presságios", na seção 12 do `docs/GDD.md`.

## User Stories

1. Como jogador, quero escolher um Presságio no dia 1, para a run já nascer diferente.
2. Como jogador, quero ver três opções com a regra inteira, para comparar.
3. Como jogador, quero recusar, para jogar a run normal quando quiser.
4. Como jogador, quero escolher antes da primeira Mão, para ela já seguir a regra.
5. Como jogador, quero o Presságio no topo da tela, com a regra ao passar o mouse.
6. Como jogador, quero cinco liberados desde a primeira run, para não esperar para variar.
7. Como jogador, quero três para liberar jogando, para ter o que buscar.
8. Como jogador com Perfil antigo, quero já ter os que os meus marcos liberam.
9. Como jogador com Febre do ouro, quero ver quanto falta e quanto tempo resta de cadência dobrada.
10. Como jogador com Maré, quero ver a fase atual, para guardar os Poderes para a hora certa.
11. Como jogador com Primogênitos, quero ver quais construções geram em dobro.
12. Como jogador com Sem volta, quero uma carta a mais na Mão, aceitando nunca trocá-la.
13. Como jogador com Olhos vendados, quero o prêmio em dobro, aceitando não ver a Onda.
14. Como jogador com Segunda vida, quero que cada tropa volte uma vez.
15. Como jogador com Reino pequeno, quero níveis pela metade do preço, aceitando ficar no 3×3.
16. Como jogador com Tempestade, quero Poderes que voltam durante a Batalha.
17. Como jogador, quero que não me ofereçam um Presságio que briga com as minhas Relíquias.
18. Como jogador, quero ver na tela final qual Presságio joguei.
19. Como desenvolvedor, quero forçar um Presságio no bot e ver a taxa de vitória dele.

## Implementation Decisions

### Escolha

- O Presságio é o primeiro da fila de escolhas. No dia 1, a primeira Mão só é distribuída depois da resposta; nos outros dias, nada muda.
- O escolhido fica no estado da run e é consultado do mesmo jeito que Casa e Relíquias.
- O sorteio tira três dos liberados que combinam com as Relíquias equipadas. Mapa do Batedor exclui Sem volta, e Terras Férteis exclui Reino pequeno.
- **Liberação** não guarda nada novo no Perfil: é lida das vitórias, do maior dia e do maior Brasão vencido.

### Efeitos

- **Cadência** (Febre do ouro e Maré): um fator para todas as tropas, no ponto em que a Sede de sangue já acelera. Só tropas; Torres ficam de fora.
- **Febre do ouro**: soma o ouro ganho com abates na Batalha e o compara com um quinto do que a Onda paga sem bônus, valor fechado no começo da Batalha.
- **Primogênitos**: dobra ou divide o Esquadrão no mesmo ponto da Gêmea e da Cidadela, antes do corte do teto.
- **Sem volta**: soma uma carta no tamanho da Mão e recusa a ordem de trocar. O Pacto que encarece a troca deixa de caber. A tela da Mão precisa aceitar 7 cartas ao lado da Reserva.
- **Olhos vendados**: esconde só na tela; a Onda é a mesma. O prêmio é dobrado ao ser entregue.
- **Segunda vida**: metade da vida máxima e uma volta a mais, somada às do Cemitério.
- **Reino pequeno**: "Expandir território" deixa de ser útil e sai de todos os sorteios, prêmios e Pactos. Os níveis pagos custam metade.
- **Tempestade**: recarrega um uso de cada Poder a cada 30 s de Batalha, contados do Grito, sem passar do máximo dele. Poder em espaço vazio não conta.

### Bot, capturas e documentação

- A aleatória sorteia entre as três opções e a recusa; a gulosa e a poupadora recusam. O bot usa um Perfil sem marcos, então só os cinco liberados aparecem sem forçar. Forçar ignora a liberação.
- Demos novas: `omen` (as três opções), `omen-hud` (o Presságio no topo com o aviso da Maré), `seven-cards` (7 cartas na Mão com a Reserva) e `blindfold` (Espólio e prévia escondidos).
- Cada ticket move a sua parte do GDD e do glossário para a forma definitiva.

## Testing Decisions

- **Um bom teste** verifica o que se vê no jogo ou o resultado de uma regra pura.
- **Cenários no `Sim`**:
  - a run começa pedindo o Presságio, sem Mão; responder distribui a Mão;
  - recusar deixa a run igual à de hoje;
  - um cenário por Presságio mostra o ganho e o custo;
  - com Sem volta, a troca de Mão é recusada, mesmo com ouro;
  - com Reino pequeno, "Expandir território" não aparece em cem Mãos nem como prêmio;
  - com Olhos vendados, o prêmio de ouro vem em dobro;
  - uma tropa com Segunda vida e Cemitério volta duas vezes;
  - a Febre do ouro não dispara com a Onda Miserável;
  - a run nova começa sem Presságio.
- **Funções puras**: liberados por Perfil, exclusão por Relíquia, fase da Maré, soma dos tempos da Febre do ouro, metade dos Primogênitos arredondada para cima.
- **Testes atuais** que começam a run com a Mão pronta passam pela recusa: o `Sim` ganha um início que já recusa o Presságio.
- **Prior art**: os testes de Casa, Relíquias, troca de Mão, Cemitério e Sede de sangue.

## Out of Scope

- Mais de um Presságio por run.
- Trocar de Presságio no meio da run.
- A lista de Presságios no Conselho (etapa 8).

## Further Notes

- **Ordem sugerida**: escolha e fila com Sem volta e Reino pequeno; Febre do ouro e Maré; Primogênitos e Segunda vida; Tempestade; Olhos vendados; opção de forçar; medição.
- **Medição**: a tabela "Dificuldade" do GDD, mais 200 runs da gulosa por Presságio. Diferença acima de 15 pontos vira ajuste.
- **Limite da medição**: o bot não vê diferença em Olhos vendados, porque não usa a prévia para decidir. Esse precisa de uma pessoa.
- **Decisões tomadas nesta spec, fora do grilling**: a Tempestade conta os 30 s a partir do Grito; a tela final mostra o Presságio.
