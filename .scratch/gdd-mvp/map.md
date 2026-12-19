# Mapa: GDD do MVP

Label: wayfinder:map

## Destination

Um documento de design (GDD) da primeira versão jogável do jogo: uma run completa de ~15 rodadas com um rei só, detalhada o bastante para ser quebrada em tickets de implementação sem decisões de design em aberto.

## Resultado

GDD compilado em [`docs/GDD.md`](../../docs/GDD.md). Todos os tickets resolvidos; o que falta decidir está em "Not yet specified" e na seção "Em aberto" do GDD.

## Notes

- Domínio: design de jogo (RTS 2D com rodadas e cartas), em Rust + Bevy, assets Tiny Swords (Free Pack).
- Toda sessão consulta `GLOSSARY.md` e usa as skills "grilling" e "domain-modeling".
- Conversa em pt-BR; termos de código em inglês.
- Design original inspirado em mecânicas do gênero; nunca recriar um jogo específico.
- Os assets disponíveis limitam o design: só existem as unidades, construções, recursos e efeitos do pacote.

## Decisions so far

- [Formato geral do jogo](issues/01-formato-geral-do-jogo.md): rodada = Preparação (tempo real, cronômetro) → Cerco (ondas PvE, tropas com IA e ordens opcionais) → Escolha de carta (1 de 3); base persistente; castelo com vida; ~15 rodadas com chefe; 3 recursos, 5 unidades, construção livre, mapa fixo.
- [Referências: ritmo de ondas e ofertas de cartas no gênero](issues/02-referencias-de-ritmo-e-ofertas.md): curva exponencial no início e linear depois, com picos de elite e respiros; preparação sem cronômetro é o padrão do gênero; ofertas 3 sem repetição, raridade com contador de azar, filtro de inúteis, peso para sinergias.
- [Economia](issues/03-economia.md): madeira constrói, ouro treina, carne paga manutenção (sem carne → Fome); fontes finitas (ouro esgota, árvores e ovelhas renovam); peão faz viagens ao castelo em ciclo automático; casas aumentam o limite de população; renda fixa de ouro + ouro por abate; estoque ilimitado.
- [Catálogo de unidades](issues/04-catalogo-de-unidades.md): peão coleta e foge para o castelo; guerreiro tanque; lanceiro alcance maior e golpe em linha; arqueiro longo alcance com flecha que sempre acerta; monge só cura unidades; treino em fila por construção, só ouro; 5 atributos; sem fogo amigo, sem níveis.
- [Catálogo de construções](issues/05-catalogo-de-construcoes.md): castelo, casa, quartel e torre iniciais; arquearia e monastério por Desbloqueio; só madeira; posicionamento livre como fundação construída por peões; construções bloqueiam passagem (funis, muralha completa permitida); reparo com madeira, exceto o castelo; ponto de encontro; demolir devolve 50%.
- [Ciclo da rodada](issues/06-ciclo-da-rodada.md): Preparação de 90 s (1ª) / 60 s, adiantar paga ouro; prévia da onda; Cerco termina quando a onda morre, economia segue ativa; fim da rodada pausado: manutenção → resumo → carta; cura total das unidades no início da Preparação; vitória imediata no chefe da rodada 15; pausa sem ordens.
- [Catálogo de cartas](issues/09-catalogo-de-cartas.md): 4 tipos (Melhoria acumulável, Desbloqueio, Poder com usos por rodada e máx. 4, Dádiva imediata); oferta de 3 com raridade 65/30/5 e contador de azar; rodadas 1–3 uma de cada tipo; filtro de cartas inúteis e peso para sinergias; reroll pago e pular; 37 cartas.
- [Combate e IA das unidades](issues/07-combate-e-ia.md): tropas com posto, raio de detecção ~5 e coleira ~6, revidam; clique direito move ignorando inimigos, A+clique move atacando; inimigos priorizam unidades, depois torres, e só derrubam outras construções se bloquearem o caminho; peões se abrigam até a onda morrer; unidades colidem. Protótipo na branch `prototype/combate-e-ia`.
- [Ondas e inimigos](issues/08-ondas-e-inimigos.md): facções por cor (vermelho equilibrado, amarelo arqueiros, roxo lanceiros e monges, preto elite e chefe); tipos entram aos poucos; 3 pontos de surgimento na beira; onda em grupos; orçamento de pontos com elites nas rodadas 5 e 10 e respiros nas 6 e 11; chefe lanceiro preto gigante na 15; castelo perde no máx. 25% por rodada.
- [Interface](issues/10-interface.md): HUD com barra de comando embaixo (seleção, construir/treinar, ordens, 4 Poderes com teclas 1–4), recursos no topo, medalhão central com cronômetro e "Começar já"; castelo como espada com marca do teto de 25%; selo de peões parados; cartas altas com cor por tipo e brilho por raridade, teclas 1–3. Protótipo na branch `prototype/interface`.

## Not yet specified

- Números de balanceamento (custos, vida, dano, escala das ondas): só depois que economia, unidades e ondas tiverem forma.
- Feedback visual e "game feel": efeitos de partícula, números de dano, tremor de câmera, destaque de recursos, e como mostrar morte e dano recebido (o pacote não tem animações para isso).
- Início e fim da run: menu inicial, tutorial ou dicas, tela de resultado.
- Dificuldade: se existe seleção de dificuldade ou só uma curva.

## Out of scope

- Outros reis e poderes de rei: o destino é uma run com um rei só.
- IA rival que coleta e constrói como jogador: substituída por ondas PvE.
- Mapa procedural: mapa fixo no MVP.
- Progressão entre runs (meta-progressão).
- Som e música: o pacote não tem áudio.
- Salvar no meio da run.
- Multiplayer.
- Cartas que exigem assets inexistentes e cartas de risco e recompensa: decidido no [Catálogo de cartas](issues/09-catalogo-de-cartas.md).
- Controle de velocidade do jogo (2x etc.): decidido no [Ciclo da rodada](issues/06-ciclo-da-rodada.md).
