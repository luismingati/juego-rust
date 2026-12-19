# Catálogo de construções

Type: grilling
Status: resolved

## Question

Quais construções existem no MVP (castelo, casa, quartel, arquearia, monastério, torre...), o que cada uma faz (já decidido: castelo treina peões, quartel treina guerreiros e lanceiros, arquearia treina arqueiros, monastério treina monges; casas aumentam o limite de população), quanto custa, quanto tempo leva para construir e se pode ser reparada? Como o peão constrói (vai até o local, leva tempo)? Construções podem ser destruídas no Cerco?

## Answer

**Construções do MVP**

| Construção | Função | Disponibilidade |
|---|---|---|
| Castelo | Treina peões; único ponto de entrega de recursos; sua vida é a vida da run | Único, presente no início; não pode ser construído |
| Casa | Aumenta o limite de população | Inicial |
| Quartel | Treina guerreiros e lanceiros | Inicial |
| Torre | Atira flechas sozinha (sem guarnição), alcance maior que o do arqueiro | Inicial |
| Arquearia | Treina arqueiros | Desbloqueio |
| Monastério | Treina monges | Desbloqueio |

**Construir**
- Custo: só madeira, paga ao posicionar e devolvida ao cancelar.
- Posicionamento livre em qualquer área de grama, numa grade de tiles, sem sobrepor construções, fontes ou unidades, sem limite de distância do castelo. Vale na Preparação e no Cerco.
- A construção nasce como Fundação. Constroem os peões selecionados; sem seleção, o peão parado mais próximo; sem nenhum parado, a fundação espera. Mais peões aceleram a obra.
- A fundação já bloqueia a passagem, tem pouca vida e, se destruída, a madeira é perdida.

**Durante o jogo**
- Construções bloqueiam a passagem de aliados e inimigos (funis). Cercar o castelo por completo é permitido; sem caminho livre, inimigos atacam a construção no caminho.
- Inimigos podem destruir construções; a destruída some (efeito de fogo/explosão) e precisa ser refeita do zero.
- Peões reparam construções danificadas gastando madeira proporcional ao dano. O castelo não pode ser reparado; sua vida só volta por cartas.
- Construções de treino têm ponto de encontro definido com clique direito; sem ele, as unidades ficam ao lado da construção.
- Demolir devolve 50% da madeira.
- Sem limite de quantidade (exceto o castelo) e sem níveis; melhorias vêm de cartas.

**Fatos dos assets**: não há sprites de obra nem de destruição; larguras em tiles: castelo 5, quartel/arquearia/monastério 3, torre/casa 2; casa tem 3 variações; não há muralhas nem cercas.

**Fica para o balanceamento**: custo, vida e tempo de obra de cada construção; alcance, dano e cadência da torre; bônus de população da casa; vida da fundação.

**Efeitos em outros tickets**: Catálogo de cartas desbloqueado. Combate e IA precisa cobrir desvio de construções e inimigos que atacam obstáculos quando não há caminho. Fog de colisão reduzido a "unidades colidem entre si?".
