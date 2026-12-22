# Protótipo da informação no Tabuleiro

Type: prototype
Status: claimed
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
