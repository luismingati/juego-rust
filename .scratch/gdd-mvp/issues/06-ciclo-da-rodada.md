# Ciclo da rodada

Type: grilling
Status: resolved

## Question

Como funciona cada transição da rodada: duração exata da Preparação, o que acontece com peões e construções em andamento quando o Cerco começa, quando o Cerco termina (todos os inimigos mortos?), em que momento a manutenção é cobrada e o resumo da rodada é mostrado, e se as unidades se curam entre rodadas?

## Answer

**Preparação**
- Cronômetro de 90 s na primeira rodada e 60 s nas demais. Necessário porque a coleta é em tempo real e árvores/ovelhas se renovam; sem ele, o jogador poderia coletar indefinidamente.
- Botão "Começar Cerco" encerra a Preparação antes e paga ouro proporcional ao tempo restante.
- No início de cada Preparação: renda fixa de ouro e cura total das unidades, exceto as com Fome. Construções e castelo não se recuperam sozinhos.
- Prévia da próxima onda visível durante toda a Preparação: tipos, quantidades e pontos de surgimento; rodadas de elite e de chefe destacadas.

**Cerco**
- A economia não para: peões seguem coletando e construindo e só fogem quando um inimigo se aproxima. Treino e construção continuam permitidos.
- Termina quando todos os inimigos da onda morrem, sem limite de tempo. Se o castelo cair, a run termina em derrota imediatamente.
- Exceção decidida em [Ondas e inimigos](08-ondas-e-inimigos.md): se o castelo perder 25% da vida máxima na rodada, os inimigos restantes fogem e o Cerco termina.

**Fim da rodada** (jogo pausado, cronômetro parado)
1. Cobrança da manutenção; quem não comer entra em Fome.
2. Resumo da rodada: inimigos abatidos, ouro ganho, carne gasta, unidades com Fome.
3. Escolha de carta.
4. Início da próxima Preparação.

**Rodada final**: derrotar o chefe da rodada 15 encerra a run em vitória imediata, sem manutenção nem Escolha de carta, direto para a tela de resultado.

**Pausa**: Esc pausa a qualquer momento; o jogador pode olhar o mapa mas não dar ordens. Controle de velocidade fora do MVP.

**Fica para o balanceamento**: duração das Preparações, valor do bônus por adiantar.

**Efeitos em outros tickets**: Ondas e inimigos precisa de pontos de surgimento mostráveis na prévia. Interface ganha cronômetro, botão de adiantar com bônus, prévia da onda, resumo da rodada, tela de pausa e tela de resultado.
