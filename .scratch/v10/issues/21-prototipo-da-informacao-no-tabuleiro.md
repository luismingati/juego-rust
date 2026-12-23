# Protótipo da informação no Tabuleiro

Type: prototype
Status: resolved
Blocked by: 02, 03, 06, 12, 13

## Question

Como mostrar tudo o que um Lote pode ter sem poluir o Tabuleiro, e o que vai só para a Ficha?

Variações descartáveis do Tabuleiro 5×5 para comparar, no caso extremo: Selo, Terreno, marca da Vidente, marca dos Alicerces, marca da Planta (contorno só ao formar e ao tocar), nível, fita da Lendária, Espelho com o ícone da copiada e a Área de influência destacada, com vários deles no mesmo Lote.

- O que fica sempre à vista, o que aparece ao passar o mouse e o que só a Ficha diz.
- Onde ficam os Terrenos apagados da próxima expansão, fora da borda.
- Onde fica o botão com os quatro desenhos das Plantas.

## Protótipo

[Protótipo da informação no Tabuleiro](https://claude.ai/artifact/8Nj46F6NMyLgya4zKoSfqU), com cópia em [`prototipos/tabuleiro.html`](../prototipos/tabuleiro.html). Lotes de 107 px, o tamanho deles no zoom inicial em 1280×720, em quatro situações (5×5 cheio, 4×4 antes de expandir, jogando uma carta e começo da run):

- **A**: um canto fixo para cada coisa. Selo em cima à esquerda, Terreno em cima à direita, Planta embaixo à esquerda e marcas à direita.
- **B**: o Terreno pinta o chão do Lote, e o Selo fica ao lado do nível.
- **C**: Tabuleiro limpo, com botões que acendem Selos, Plantas ou Marcas.

## Answer

Fica a **versão A**, com um canto fixo para cada coisa. As regras estão em "Informação no Tabuleiro", na [seção 12 do GDD](../../../docs/GDD.md). Luis aceitou as cinco recomendações:

1. **Versão A**. A construção diminui um pouco para caber (86% no protótipo).
2. **Selo pelo efeito**, com o nome só na Ficha. A Fincada usa um cadeado; o protótipo mostra uma seta.
3. **Na Batalha** ficam só construção, nível e Terreno.
4. **Terrenos da próxima expansão** apagados, com borda tracejada, só no Planejamento.
5. **"Plantas do reino"** acima do Tabuleiro. Aberto, contorna todas as Plantas formadas, ideia que veio da versão C.
