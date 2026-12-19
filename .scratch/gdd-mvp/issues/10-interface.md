# Interface

Type: prototype
Status: resolved
Blocked by: 06, 09

## Question

Como o jogador vê e usa as informações da run: recursos, limite de população, peões parados, cronômetro e rodada atual, vida do castelo, menu de construção e de treino, painel da unidade selecionada, cronômetro com botão de adiantar o Cerco e o bônus correspondente, prévia da próxima onda, resumo da rodada, tela de Escolha de carta (tipo e raridade das cartas, reroll com preço, pular), barra de até 4 Poderes com usos restantes e escolha de alvo, tela de pausa, telas de vitória e derrota? Validar com um protótipo usando os elementos de UI do pacote.

## Answer

Protótipo com 3 variações (barra de comando, cantos limpos, pergaminho lateral) sobre uma captura real do jogo, na branch `prototype/interface` (`prototypes/interface.prototype.html`, abrir no navegador; ←/→ troca variação, ↑/↓ troca tela).

- **Layout do HUD:** base na variação "Barra de comando". Faixa de recursos no topo (madeira, ouro, carne, população). Painel de madeira embaixo com retrato e vida da seleção, botões de construir/treinar (bloqueados mostram "Desbloqueio") e ordens de combate (Parar, Segurar posto, Mover atacando). Medalhão central no topo com rodada, cronômetro e botão "Começar já · +N ouro" durante a Preparação. Prévia da próxima onda (facção, composição, ponto de entrada) num papel no canto superior direito. Descartado o pergaminho lateral, que esconde o flanco leste.
- **Escolha de carta:** três cartas altas lado a lado, com faixa colorida pelo tipo (azul Melhoria, amarelo Desbloqueio, vermelho Poder, roxo Dádiva) e brilho pela raridade (comum sem brilho, incomum azul, rara dourado). A carta mostra arte, nome, efeito e contexto ("Você tem 1 de 3", "Novo", "Ocupa 1 dos 4 espaços"). Teclas 1–3 escolhem. Botões "Trocar oferta (preço)" e "Pular (+ouro)" abaixo.
- **Vida do castelo:** barra em forma de espada. Durante o Cerco fica grande no topo, com faixa listrada vermelha marcando até onde o castelo pode cair nesta rodada (teto de 25%). Na Preparação aparece menor, só informativa.
- **Peões parados:** selo vermelho com a contagem, perto dos recursos, visível só quando houver peão parado. Clique ou tecla `.` seleciona o próximo peão parado e leva a câmera até ele.
- **Poderes:** 4 espaços no lado direito do painel de baixo, teclas 1–4, usos restantes no canto ("2/2"). Esgotado mostra o selo "recarrega próx. rodada"; espaço vazio fica apagado. Usar = tecla e clique no alvo; botão direito cancela.
- **Telas sobrepostas:** mesmo padrão visual. Resumo da rodada com faixa "Rodada N concluída" e três cartões de papel (abatidos e ouro, dano no castelo, manutenção em carne), 3 s antes das cartas. Pausa em papel (continuar, reiniciar, sair). Vitória e derrota com faixa grande azul/vermelha e estatísticas da run.
- **Elementos do pacote usados:** Banner, Paper, Wood Table e Slots, Ribbons, Big Buttons e Swords (barra de vida) de `UI Elements`, recortados como 9-slice.
