# Protótipo do Espólio

Type: prototype
Status: resolved
Blocked by: 01, 06

## Question

Como fica a tela do Espólio com o conjunto da Facção e a chance da carta em cada opção, e com a Paz, que deixa só duas Facções?

Variações descartáveis da tela para comparar, nos casos extremos: 3 Facções, uma delas com 3 Traços pela Guerra, e só 2 Facções pela Paz. Tem de caber junto o ouro por fonte e o relatório por construção.

## Protótipo

[Protótipo do Espólio](https://claude.ai/artifact/KvfVRoMpRxDNuqR6gPY8p4), com cópia em [`prototipos/espolio.html`](../prototipos/espolio.html). Três versões em 1280×720, em cinco casos (dia normal, Guerra, Paz, elite amanhã e Olhos vendados), com 14 linhas no relatório e 8 fontes de ouro:

- **A**: a tela de hoje, com o conjunto e a chance em cada carta. O relatório inteiro não cabe junto das cartas.
- **B**: resultado numa coluna à esquerda e uma linha por Facção à direita.
- **C**: cartas grandes com o efeito de cada carta do conjunto escrito, e o resultado numa barra que abre uma gaveta.

## Answer

Fica a **versão C**: a escolha do inimigo em destaque e o resultado numa barra que abre uma gaveta. As regras estão em "Tela do Espólio", na [seção 12 do GDD](../../../docs/GDD.md).

- A carta grande tem espaço para o caso mais cheio: Guerra com 3 Traços e as 4 cartas da Roxa, com os efeitos escritos.
- O relatório completo não cabe junto das cartas em 1280×720, então vai para a gaveta.
- Seguem o que o protótipo mostrou, sem objeção do Luis, mas também sem confirmação à parte: cartas que já saíram ficam apagadas, um clique escolhe e segue, e o dia fixo tem uma carta só.
