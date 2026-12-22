# Protótipo da tela do Conselho

Type: prototype
Status: resolved
Blocked by: 10

## Question

Como Maestria, Provações e Presságios cabem no Conselho, entre a aba Reino e as Crônicas?

Variações descartáveis da tela para comparar, no caso extremo: as quatro Casas liberadas com as duas regras e a contagem de vitórias, Brasão V, Relíquias com os 3 Espaços, uma Provação escolhida entre seis, e as marcas de cada uma com o maior Brasão.

- Onde se escolhe a Provação, e o que a primeira run mostra enquanto elas estão fechadas.
- Onde aparecem os Presságios ainda não liberados e o marco de cada um.
- Onde fica o título de quem venceu as seis Provações.

## Protótipo

[Protótipo do Conselho](https://claude.ai/artifact/LE9YFijeSRLmig71WPRqE9), com cópia em [`prototipos/conselho.html`](../prototipos/conselho.html). Três versões em 1280×720, em quatro Perfis (tudo liberado, primeira run, primeira vitória e seis Provações vencidas):

- **A**: Provação vira a quarta coluna do Reino. A regra alternativa só aparece ao escolhê-la, e o Códice perde ingredientes e efeitos para os Presságios caberem nas Crônicas.
- **B**: resumo "Sua run" à esquerda e o detalhe do item à direita.
- **C**: aba nova "Provações", com os Presságios ao lado. O Reino mostra as Casas em cartões grandes, e um resumo da run acompanha o "Começar" em todas as abas.

A aba Crônicas de hoje já está cheia: Façanhas e três fileiras do Códice, com 12 Fusões.

## Answer

Fica a **versão C**, com uma aba nova para as Provações. As regras estão em "Tela do Conselho", na [seção 12 do GDD](../../../docs/GDD.md). Luis aceitou as cinco recomendações:

1. **Versão C**: as Casas ganham cartões grandes no Reino, e as Crônicas ficam como estão.
2. **Primeira run**: a aba Provações existe, fechada, sem nomes nem regras das seis.
3. **Presságios**: os oito na mesma aba, só para consulta. O bloqueado mostra o nome e o marco, sem a regra.
4. **Título**: Coroa Inabalável, embaixo de "Conselho", em todas as abas.
5. **Memória**: ao abrir o Conselho, a Provação volta para "Nenhuma" e a regra da Casa, para a original.
