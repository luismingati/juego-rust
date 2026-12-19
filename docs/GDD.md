# GDD do MVP

Documento de design da primeira versão jogável: uma run completa de 15 rodadas com um rei só. Os termos seguem o [`GLOSSARY.md`](../GLOSSARY.md). O detalhe e o raciocínio de cada decisão ficam nos tickets em [`.scratch/gdd-mvp/issues/`](../.scratch/gdd-mvp/issues/); este documento é a versão consolidada para implementar.

Números marcados como **referência** são ponto de partida, não decisão: o balanceamento ajusta depois.

## 1. Visão

RTS 2D medieval em que o jogador defende seu castelo contra ondas de inimigos ao longo de rodadas. Em cada rodada ele coleta recursos, constrói e treina tropas em tempo real; depois a onda ataca; no fim, escolhe uma carta que muda as regras a seu favor, como num roguelike.

- **Plataforma**: desktop, mouse e teclado.
- **Motor**: Rust + Bevy, assets Tiny Swords (Free Pack).
- **Duração**: 20–30 min por run.
- **Vitória**: derrotar o chefe da rodada 15.
- **Derrota**: o castelo chega a zero de vida.

## 2. Estrutura da run

```
Run = 15 × Rodada
Rodada = Preparação → Cerco → Fim da rodada (manutenção → resumo → Escolha de carta)
```

- A base é persistente: construções, tropas sobreviventes e recursos passam de uma rodada para a outra. Perdas são permanentes.
- O mapa é fixo, desenhado à mão, igual em toda run.
- **Início da run**: castelo, 3 peões, 2 guerreiros e madeira e ouro suficientes para a primeira casa ou a primeira tropa.

### 2.1 Preparação

- Cronômetro de **120 s na rodada 1** e **75 s nas demais**.
- Botão **"Começar já"** encerra a Preparação antes e dá ouro proporcional ao tempo restante.
- No início de cada Preparação:
  - renda fixa de ouro;
  - cura total das unidades, exceto as com Fome;
  - usos dos Poderes recarregam.
- Construções e castelo não se recuperam sozinhos.
- A prévia da próxima onda fica visível o tempo todo: facção, tipos, quantidades e pontos de surgimento. Rodadas de elite e de chefe aparecem em destaque.

### 2.2 Cerco

- A economia não para: peões seguem coletando e construindo (e fogem quando um inimigo se aproxima); treino e construção continuam permitidos.
- Termina quando todos os inimigos da onda morrem, sem limite de tempo.
- **Teto de dano ao castelo**: se o castelo perder 25% da vida máxima na rodada, os inimigos restantes fogem e o Cerco termina.
- Se o castelo chegar a zero, derrota imediata.

### 2.3 Fim da rodada

Jogo pausado, cronômetro parado.

1. **Manutenção**: cada unidade come 1 de carne. Quem não comer entra em Fome na rodada seguinte.
2. **Resumo**: inimigos abatidos, ouro ganho, dano no castelo, carne gasta, unidades com Fome (3 s).
3. **Escolha de carta** (seção 7).
4. Começa a próxima Preparação.

Na rodada 15, derrotar o chefe encerra a run em vitória imediata, sem manutenção nem carta.

### 2.4 Pausa

Esc pausa a qualquer momento. Com o jogo pausado dá para mover a câmera, mas não dar ordens. Sem controle de velocidade.

## 3. Economia

### 3.1 Recursos

| Recurso | Uso | Fontes |
|---|---|---|
| Madeira | Construir e reparar | Árvores |
| Ouro | Treinar unidades, trocar oferta de cartas, adiantar o Cerco (recebe) | Pedras de ouro, renda fixa, ouro por abate |
| Carne | Manutenção | Ovelhas |

O estoque é ilimitado e recursos nunca se perdem.

### 3.2 Fontes

Toda fonte tem quantidade limitada.

- **Pedra de ouro**: esgota de vez e encolhe visualmente (6 tamanhos de sprite). O ouro é o recurso disputado do mapa.
- **Árvore**: vira toco ao acabar e volta a crescer depois de algumas rodadas.
- **Ovelha**: morre ao ser abatida; novas aparecem no pasto entre rodadas, até um limite.

### 3.3 Coleta

- O peão vai até a fonte, trabalha, leva uma Carga até o castelo (único ponto de entrega) e repete.
- Ao esgotar a fonte, o peão procura sozinho a fonte mais próxima do mesmo tipo; se não houver nenhuma por perto, para.
- Peão sem ordem fica parado e não coleta sozinho. A interface avisa quando há peões parados.

### 3.4 Manutenção e Fome

- Ordem de alimentação: peões primeiro, depois tropas mais antigas.
- **Fome**: dura a rodada seguinte; −25% de dano e sem cura total no início da Preparação. Ninguém morre de fome.

### 3.5 População

- Limite de população = base do castelo + bônus por casa. Treinar exige espaço livre.
- Se uma casa cair e as unidades vivas passarem do limite, ninguém morre; só não dá para treinar até abrir espaço.

## 4. Unidades

### 4.1 Catálogo

| Unidade | Papel | Treinada em | Disponibilidade |
|---|---|---|---|
| Peão | Coleta, constrói e repara. Não luta. | Castelo | Inicial |
| Guerreiro | Linha de frente corpo a corpo; muita vida, dano médio. | Quartel | Inicial |
| Lanceiro | Corpo a corpo com alcance maior; dano alto, vida média; golpe atinge todos os inimigos em linha. | Quartel | Carta "Lanceiros" |
| Arqueiro | Longo alcance; dano baixo a médio; pouca vida; flecha teleguiada que sempre acerta (some se o alvo morrer no caminho). | Arquearia | Carta "Arquearia" |
| Monge | Não ataca; cura o aliado ferido mais próximo dentro do alcance. Não cura construções. | Monastério | Carta "Monastério" |

### 4.2 Regras

- **Atributos**: vida, dano, alcance, intervalo entre ataques, velocidade. Sem armadura, crítico, esquiva, níveis ou experiência.
- Sem tabela de vantagens entre tipos e sem fogo amigo.
- **Custo**: só ouro. Ordem: Peão < Guerreiro < Arqueiro < Lanceiro ≈ Monge.
- **Treino**: fila por construção, com tempo de treino. O custo é pago ao enfileirar e devolvido ao cancelar. Vale na Preparação e no Cerco.
- Cartas afetam todas as unidades do tipo, inclusive as já existentes.
- As animações de defesa (Guerreiro e Lanceiro) só aparecem com cartas que as usam (ex.: Escudos).

### 4.3 Restrições dos assets

- Nenhuma unidade tem animação de morte nem de dano recebido.
- O monge não tem animação de ataque.
- O peão só tem animações de ferramenta.
- O lanceiro tem ataque e defesa em 5 direções.

## 5. Construções

### 5.1 Catálogo

| Construção | Largura | Função | Disponibilidade |
|---|---|---|---|
| Castelo | 5 tiles | Treina peões; ponto de entrega; sua vida é a vida da run | Único, já presente; não pode ser construído nem reparado |
| Casa | 2 | Aumenta o limite de população (3 variações visuais) | Inicial |
| Quartel | 3 | Treina guerreiros e lanceiros | Inicial |
| Torre | 2 | Atira flechas sozinha no inimigo mais próximo; alcance maior que o do arqueiro | Inicial |
| Arquearia | 3 | Treina arqueiros | Carta |
| Monastério | 3 | Treina monges | Carta |

### 5.2 Construir

- Custo só em madeira, pago ao posicionar e devolvido ao cancelar.
- Posicionamento livre em qualquer grama, numa grade de tiles, sem sobrepor construções, fontes ou unidades, a qualquer distância do castelo. Vale na Preparação e no Cerco.
- A construção nasce como **Fundação**. Quem constrói:
  1. os peões selecionados;
  2. sem seleção, o peão parado mais próximo;
  3. sem peão parado, a fundação espera.
- Mais peões aceleram a obra.
- A fundação já bloqueia a passagem e tem pouca vida; se for destruída, a madeira é perdida.

### 5.3 Durante o jogo

- Construções bloqueiam a passagem de aliados e inimigos, o que permite criar funis. Cercar o castelo por completo é permitido.
- Construção destruída some (efeito de fogo ou explosão do pacote) e precisa ser refeita do zero.
- Peões reparam construções danificadas gastando madeira proporcional ao dano.
- Construções de treino têm ponto de encontro (clique direito com a construção selecionada); sem ele, as unidades ficam ao lado da construção.
- Demolir devolve 50% da madeira.
- Sem limite de quantidade (exceto o castelo) e sem níveis.

## 6. Combate e IA

Validado no protótipo da branch `prototype/combate-e-ia`.

### 6.1 Tropas aliadas

- Cada tropa tem um **Posto**: onde foi deixada ou para onde foi mandada.
- **Raio de detecção** ~5 tiles (arqueiro: o maior entre isso e o próprio alcance). A tropa ataca o inimigo mais próximo dentro do raio.
- A tropa revida quem a atacar de fora do raio, se o atacante estiver dentro da Coleira.
- **Coleira** ~6 tiles do posto: ao passar disso, a tropa larga o alvo e volta ao posto ignorando inimigos até chegar.
- Monge cura o aliado ferido mais próximo dentro do raio; sem feridos, volta ao posto.
- Torres atacam o inimigo mais próximo dentro do alcance.

### 6.2 Ordens

| Entrada | Efeito |
|---|---|
| Clique esquerdo / arrastar | Seleciona (Shift adiciona) |
| Clique direito | Move ignorando inimigos; o destino vira o novo posto |
| A + clique direito | Move atacando quem aparecer no caminho |
| Parar | Cancela a ordem; o lugar atual vira o posto |
| Segurar posto | A tropa não sai do lugar para perseguir |

Uma ordem tem prioridade sobre a IA até ser concluída.

### 6.3 Inimigos

- Marcham até o castelo pelo menor caminho, contornando construções.
- **Prioridade de alvo**:
  1. unidades dentro do raio;
  2. torres dentro do raio;
  3. outras construções, só quando bloqueiam o caminho.
- Revidam quem os atacar.
- Sem caminho livre até o castelo, derrubam a construção que bloqueia o caminho de menor custo e seguem pela brecha.

### 6.4 Peões

Fogem para o castelo quando um inimigo chega a ~4 tiles e ficam abrigados até a onda inteira morrer; depois voltam ao trabalho sozinhos. Peões longe da onda continuam trabalhando.

### 6.5 Movimento

Unidades colidem entre si (se empurram, não se sobrepõem). Pathfinding em grade com 8 direções, sem cortar cantos de construções.

## 7. Ondas e inimigos

### 7.1 Facções

Todas as facções usam os mesmos atributos por tipo de unidade; o que muda é a composição da onda. A prévia mostra a facção.

| Facção | Composição |
|---|---|
| Vermelha | Equilibrada: guerreiros com alguns arqueiros |
| Amarela | Muitos arqueiros; pune quem não tem linha de frente |
| Roxa | Lanceiros com monges que curam os inimigos |
| Preta | Elite e chefe; aparece nas rodadas 5, 10 e 15 |

### 7.2 Tipos

| Tipo | A partir da rodada |
|---|---|
| Guerreiro | 1 |
| Arqueiro | 3 |
| Lanceiro | 5 |
| Monge (cura inimigos) | 8 |

Não há peões inimigos.

### 7.3 Entrada

- 3 pontos de surgimento fixos na beira da ilha. Os inimigos saem da água com o efeito de respingo do pacote.
- Pontos usados: 1 no início, 2 a partir da rodada 6, 3 a partir da 11. A prévia mostra quais.
- A onda entra em grupos espaçados por ~10 s.

### 7.4 Curva de dificuldade

Cada inimigo vale pontos, e cada rodada tem um orçamento de pontos.

| Regra | Referência |
|---|---|
| Orçamento | 10 pontos na rodada 1; ×1,30 por rodada até a 7ª; depois +8 por rodada |
| Elite (rodadas 5 e 10) | +20% de orçamento, unidades pretas, anunciadas na prévia |
| Respiro (rodadas 6 e 11) | −20% de orçamento |
| Rodada 14 | um pouco mais leve antes do chefe |
| Vida dos inimigos | +6% por rodada sobre a base |
| Inimigos vivos ao mesmo tempo | teto de 80 |

- **Elite**: unidade preta com ~4× vida e ~2× dano; vale muito mais pontos.
- **Chefe (rodada 15)**:
  - lanceiro preto em escala 1,6×, com muita vida e golpe em linha devastador;
  - derruba qualquer construção no caminho;
  - chega com escolta de ~60% do orçamento da rodada 14;
  - anunciado em destaque na prévia a partir da rodada 13.
- **Ouro por abate**: proporcional aos pontos do inimigo.

## 8. Cartas

### 8.1 Tipos

| Tipo | Comportamento | Cor na interface |
|---|---|---|
| Melhoria | Passiva e permanente; acumula até um máximo por carta | Azul |
| Desbloqueio | Libera unidade ou construção; só aparece até ser obtido | Amarelo |
| Poder | Habilidade ativa com usos por rodada; escolher de novo aumenta os usos; máximo de 4 (o 5º exige descartar um) | Vermelho |
| Dádiva | Efeito único aplicado na hora; também é a carta reserva quando não há cartas válidas | Roxo |

### 8.2 Oferta

- 3 cartas diferentes. O jogador escolhe 1, troca a oferta ou pula.
- **Raridade** por posição: comum/incomum/rara = 65/30/5%. Na escolha logo após uma rodada de elite, fica 50/40/10%.
- **Contador de azar** (escondido): aumenta a chance de rara a cada comum sorteada e zera quando sai uma rara. Referência: começa em −5 pontos, +1 por comum, teto de +25.
- **Variedade**: nas rodadas 1–3, a oferta tem exatamente uma Melhoria, um Desbloqueio e um Poder; depois, sorteio livre com no máximo 2 cartas do mesmo tipo.
- **Filtro**: nunca oferece carta para algo que o jogador não tem nem pode ter, Desbloqueio já obtido ou Melhoria no máximo. Cartas com pré-requisito só aparecem depois dele. Cartas cujas etiquetas combinam com as unidades e construções do jogador têm peso ×2.
- **Trocar oferta**: a primeira troca da run é grátis; depois custa ouro, com preço crescente dentro da mesma escolha, que volta ao valor inicial na rodada seguinte.
- **Pular**: dá um pouco de ouro.

### 8.3 Poderes

Usáveis a qualquer momento, na Preparação ou no Cerco. O jogador aperta a tecla (1–4) ou o botão e, se o poder precisar, clica no alvo no mapa; o botão direito cancela. Os usos recarregam no início de cada Preparação.

### 8.4 Catálogo (37 cartas)

**Desbloqueios** (comuns): Lanceiros, Arquearia, Monastério.

**Melhorias de economia**

| Carta | Raridade | Efeito | Máx. |
|---|---|---|---|
| Machados afiados | comum | Madeira coletada 25% mais rápido | 3 |
| Picaretas reforçadas | comum | Ouro coletado 25% mais rápido | 3 |
| Pastoreio | comum | Mais ovelhas no pasto e renascimento mais rápido | 2 |
| Impostos | comum | Renda fixa +50% | 3 |
| Casas amplas | comum | Cada casa +2 de população | 2 |
| Mochilas | incomum | Carga dos peões +1 | 2 |
| Ração | incomum | Peões não pagam manutenção | 1 |

**Melhorias de tropas**

| Carta | Raridade | Efeito | Máx. | Exige |
|---|---|---|---|---|
| Esgrima | comum | Guerreiros +15% de dano | 3 | — |
| Flechas de ferro | comum | Arqueiros +15% de dano | 3 | Arquearia |
| Bênção | comum | Monges curam +30% | 3 | Monastério |
| Botas | comum | Tropas +10% de velocidade | 2 | — |
| Recrutamento | comum | Treino 25% mais rápido | 2 | — |
| Escudos | incomum | Guerreiros bloqueiam 20% do dano (animação de defesa) | 2 | — |
| Lanças longas | incomum | Lanceiros com mais alcance e linha de golpe maior | 2 | Lanceiros |
| Arco longo | incomum | Arqueiros +20% de alcance | 2 | Arquearia |
| Veteranos | rara | Tropas treinadas nascem com +25% de vida | 1 | — |
| Peregrinos | rara | Cura dos monges em área | 1 | Bênção |

**Melhorias de construções**

| Carta | Raridade | Efeito | Máx. | Exige |
|---|---|---|---|---|
| Alvenaria | comum | Construções +30% de vida | 3 | — |
| Carpinteiros | comum | Obras 30% mais rápidas e reparo mais barato | 2 | — |
| Torres de vigia | incomum | Torres +25% de alcance | 2 | — |
| Flechas incendiárias | rara | Flechas das torres causam dano em área | 1 | Torres de vigia |
| Espólio | rara | Ouro por abate em dobro | 1 | — |

**Poderes**

| Carta | Raridade | Efeito |
|---|---|---|
| Chuva de flechas | comum | Dano numa área escolhida |
| Grito de guerra | comum | Tropas +30% de dano e velocidade por 10 s |
| Colheita | comum | Peões coletam em dobro por 20 s |
| Cura divina | incomum | Cura todas as unidades numa área |
| Incêndio | incomum | Área de fogo com dano contínuo por alguns segundos |
| Explosão | rara | Dano muito alto numa área pequena |

**Dádivas**

| Carta | Raridade | Efeito |
|---|---|---|
| Reparo do castelo | comum | Castelo recupera 30% da vida |
| Carregamento de madeira | comum | Ganha madeira |
| Baú de ouro | comum | Ganha ouro |
| Banquete | comum | Ganha carne |
| Novos colonos | incomum | Ganha 2 peões, mesmo acima do limite de população |
| Restauração | rara | Castelo recupera toda a vida |

## 9. Interface

Validada no protótipo da branch `prototype/interface`. Usa os elementos de `UI Elements` do pacote (Banner, Paper, Wood Table, Ribbons, Big Buttons, Swords) em 9-slice.

### 9.1 HUD

- **Topo, faixa de recursos**: madeira, ouro, carne e população (atual/limite). O selo vermelho "N peões parados" fica visível só quando houver peão parado; clicar nele ou apertar `.` seleciona o próximo peão parado e leva a câmera até ele.
- **Topo, centro**:
  - Na Preparação: medalhão com a rodada (N/15), o cronômetro e o botão "Começar já · +N ouro".
  - No Cerco: faixa "Rodada N · Cerco · X inimigos".
- **Vida do castelo**: barra em forma de espada. No Cerco fica grande no topo, com uma faixa listrada vermelha marcando até onde o castelo pode cair nesta rodada (teto de 25%). Na Preparação aparece menor, só informativa.
- **Topo, direita**: prévia da próxima onda (facção, composição com ícones, ponto de entrada).
- **Barra de comando** (painel de madeira embaixo):
  - à esquerda, retrato e vida da seleção (ou os retratos de cada unidade, se houver várias);
  - no centro, os botões contextuais:
    - peão: construir, com custo; bloqueadas mostram "Desbloqueio";
    - construção de treino: treinar e a fila;
    - tropas: Parar, Segurar posto, Mover atacando;
  - à direita, os 4 espaços de Poder com as teclas 1–4. Cada espaço mostra os usos restantes no canto; esgotado mostra "recarrega próx. rodada"; vazio fica apagado.

### 9.2 Telas sobrepostas

- **Resumo da rodada**: faixa "Rodada N concluída" e três cartões de papel (abatidos e ouro ganho, dano no castelo, manutenção em carne); dura 3 s antes das cartas.
- **Escolha de carta**: faixa "Escolha uma carta" e três cartas altas lado a lado. Cada carta tem faixa colorida pelo tipo e brilho pela raridade: comum sem brilho, incomum azul, rara dourado. Mostra arte, nome, efeito e contexto ("Você tem 1 de 3", "Novo", "Ocupa 1 dos 4 espaços"). As teclas 1–3 escolhem. Abaixo ficam os botões "Trocar oferta (preço)" e "Pular (+ouro)".
- **Pausa**: painel de papel com Continuar, Reiniciar e Sair.
- **Vitória / derrota**: faixa grande azul ou vermelha com as estatísticas da run.

## 10. Controles

| Entrada | Ação |
|---|---|
| WASD / setas / arrastar com botão do meio | Mover a câmera |
| Roda do mouse | Zoom |
| Clique esquerdo / arrastar | Selecionar (Shift adiciona) |
| Clique direito | Mover / definir ponto de encontro |
| A + clique direito | Mover atacando |
| 1–4 | Poderes (na Escolha de carta, 1–3 escolhem a carta) |
| `.` | Próximo peão parado |
| Esc | Pausa / cancelar alvo ou posicionamento |

## 11. Em aberto

Estes assuntos estão dentro do MVP, mas ainda não foram decididos:

- **Balanceamento**:
  - custos, vida, dano, alcance, cadência e velocidade de cada unidade, construção e torre;
  - rendimento das fontes e tamanho da carga;
  - renda fixa, ouro por abate e por adiantar;
  - limite de população;
  - pontos por inimigo e orçamento exato por rodada;
  - valores das cartas, usos por rodada dos Poderes e preços de troca e pular;
  - raios de detecção, coleira e fuga.
- **Feedback visual**: como mostrar dano recebido e morte sem animações próprias; números de dano, tremor de câmera, partículas; destaque de recursos.
- **Início e fim da run**: menu inicial, tutorial ou dicas, conteúdo exato da tela de resultado.
- **Dificuldade**: se há seleção de dificuldade ou só uma curva.

## 12. Fora do escopo

- Outros reis e poderes de rei.
- IA rival que coleta e constrói.
- Mapa procedural.
- Progressão entre runs.
- Som e música.
- Salvar no meio da run.
- Multiplayer.
- Controle de velocidade.
- Cartas que exigem assets inexistentes (muralhas, unidades novas, montarias, magias com animação própria) e cartas de risco e recompensa.
