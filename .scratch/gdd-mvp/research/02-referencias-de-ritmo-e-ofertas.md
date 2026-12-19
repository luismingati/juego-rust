# Referências: ritmo de ondas e ofertas de cartas no gênero

Pesquisa para o ticket `issues/02-referencias-de-ritmo-e-ofertas.md`. Vocabulário conforme `GLOSSARY.md` (Run, Rodada, Preparação, Cerco, Escolha de carta, Onda, Carta, Melhoria, Desbloqueio, Poder).

## Como ler este documento

- **[Fato]**: afirmação com fonte citada. A qualidade da fonte é indicada:
  - *código*: código-fonte ou reimplementação fiel do código do jogo (o mais confiável que existe para jogos fechados);
  - *wiki*: wiki de comunidade, normalmente com dados extraídos do jogo;
  - *dev*: fala ou texto dos próprios desenvolvedores;
  - *fraca*: guia, fórum ou página não oficial sem dados extraídos; use só como indício.
- **[Síntese]**: conclusão minha a partir dos fatos. Não é fonte.

Limitações: as wikis do Fandom (Slay the Spire, Vampire Survivors, Kingdom, Bloons) bloqueiam acesso automatizado, então usei espelhos, código ou trechos de busca. Não encontrei fonte primária com números de Kingdom Two Crowns nem de They Are Billions além de guias de campanha. A palestra da GDC de Slay the Spire foi consultada só por meio de resumos.

---

## (a) Curva de dificuldade das ondas

### Fatos

**Thronefall: orçamento de pontos ligado à economia simulada do jogador** *(wiki, modo Eternal Trials, provavelmente extraído do jogo)*
- Cada onda recebe "pontos de dificuldade" (DP) e gasta esses pontos para comprar inimigos. Cada tipo de inimigo tem um custo: camponês 0,6; espadachim 2; arqueiro 1,6; catapulta 6; ogro 17; aríete 18. A versão elite custa 6 vezes a normal e tem 4 vezes a vida e 3 vezes o dano.
- O DP cresce **de forma exponencial nos 7 primeiros estágios e linear depois**. Também é proporcional ao **gasto total em defesa simulado até aquela onda**. A simulação supõe 50% do ouro em economia e 50% em defesa por dia, e 100% em defesa nos dois últimos dias.
- Alguns inimigos têm um "Gold Limit": só aparecem se o jogador simulado já tiver investido um mínimo em defesa.
- Há um teto de 200 inimigos. Acima disso, grupos de 6 inimigos iguais viram 1 elite.
- Fonte: https://throne-fall.github.io/game-content/eternal-trials.html

**Thronefall: exemplo de mapa feito à mão (Nordfels, 13 noites)** *(wiki de fã)*
- Ondas: 3 espadachins, 8, 8+2, 24 arqueiros, 15 corredores, 20+20, 15 vespas, 30+10+10, 25 vespas+5 ogros, 90 espadachins+3 ogros, 50+30, **5 caçadores (onda 12, quase vazia)**, e a onda final com cerca de 200 inimigos de 7 tipos.
- Padrões visíveis: muitas ondas são de um tipo só, cada uma testando uma defesa específica. O número de inimigos cresce cerca de 30 vezes entre a noite 1 e a 10. Há uma pausa explícita antes do final, e a onda final junta todos os tipos.
- Fonte: https://throne-fall.github.io/game-content/maps/nordfels

**Brotato: 20 ondas, crescimento linear por inimigo e ondas de pico fixas** *(wiki)*
- A vida de cada inimigo é `base + hp_por_onda × (onda − 1)`, ou seja, **linear**. O dano segue a mesma forma. A velocidade não escala.
- Nos níveis de perigo 2 a 5 aparecem ondas "desafiadoras" (elite ou horda) nas ondas 11/12, 14/15 e 17/18. As duas primeiras têm 60% de chance de elite e 40% de horda, e a terceira é sempre elite. **A próxima onda especial é anunciada na loja.**
- A onda 20 traz 1 ou 2 chefes com cerca de 29.250 de vida. Elites que aparecem nas ondas 11/12 vêm com 75% da vida, o que suaviza o primeiro pico.
- Há um teto de 100 inimigos na tela.
- Fontes: https://brotato.wiki.spellsandguns.com/Waves e https://brotato.wiki.spellsandguns.com/Enemies

**Risk of Rain 2: multiplicador por estágio sobre uma base linear no tempo** *(wiki)*
- `coeff = (playerFactor + minutos × 0,0506 × dificuldade × jogadores^0,2) × 1,15^estágiosConcluídos`
- Cada nível de inimigo dá +30% de vida e +20% de dano. O "diretor" acumula créditos lineares em `coeff` e compra grupos de inimigos. Elites custam 6 vezes (ou 36 vezes) o inimigo normal.
- Fonte: https://riskofrain2.wiki.gg/wiki/Difficulty

**Rogue Tower: degraus a cada 10 ondas** *(patch note do dev, via busca; a página bloqueia acesso direto)*
- Vida e dano dos inimigos passaram a seguir valores fixos que sobem um degrau a cada 10 ondas, uma vez por mini-chefe.
- Fonte: https://steamdb.info/patchnotes/15091741

**Bloons TD 6: rampa extra só depois do conteúdo "normal"** *(wiki, via busca)*
- O modo Hard termina na rodada 80. Nas rodadas 81 a 100, a vida dos MOABs sobe 2% por rodada (x1,02 até x1,4), e a velocidade também passa a subir. Ou seja, a rampa multiplicativa pesada fica reservada ao modo livre (freeplay).
- Fontes: https://bloons.fandom.com/wiki/Late_Game_and_Freeplay_(BTD6) e https://www.bloonswiki.com/Freeplay

**9 Kings: 33 "anos", um por rodada, com eventos fixos e batalha final** *(wiki)*
- Batalha final no ano 33, em que perder custa todas as vidas e não só uma. Conselho Real no ano 4, Diplomata no ano 8 (troca o rei inimigo e o conjunto de cartas inimigas) e Mercador no ano 12.
- Um patch deixou os inimigos mais fracos nos primeiros anos.
- Fontes: https://9kings.wiki.gg/wiki/Events e https://9kings.wiki.gg/wiki/Patch_Notes

**They Are Billions e Kingdom Two Crowns** *(fraca)*
- They Are Billions: nas missões de campanha, ondas periódicas cerca de a cada 12 dias (ex.: dias 28, 40, 52, 64). A onda final (por volta dos dias 61 a 72) manda todos os zumbis restantes do mapa e é muito mais forte que as periódicas. Fonte: https://gamerwalkthroughs.com/they-are-billions/missions-34-40/
- Kingdom Two Crowns: ondas noturnas e "Blood Moons" mais fortes, concentradas em um lado. O jogo dá pistas visuais (fases da lua) antes da Blood Moon. Fontes: https://kingdomthegame.fandom.com/wiki/Waves e https://blog.eu.playstation.com/2020/04/17/kingdom-two-crowns-update-brings-bloodstained-ritual-of-the-night-to-the-micro-strategy-title-this-month/

**Thronefall: filosofia dos devs** *(dev)*
- O jogo começa simples e fica mais complexo com o tempo, para que o jogador nunca se sinta sobrecarregado nem entediado.
- Construções destruídas renascem de graça a cada manhã, mas as econômicas não produzem ouro na manhã em que renascem. Isso é perdão com custo, contra o efeito bola de neve negativo.
- Fonte: https://gamedeveloper.com/design/mastering-minimalism-and-layering-complexity-with-strategy-game-thronefall

### Síntese

1. **Forma da curva.** Os jogos analisados não usam um exponencial puro ao longo da run inteira:
   - Thronefall usa exponencial no início e linear depois.
   - Risk of Rain 2 usa um multiplicador de cerca de 1,15 por estágio sobre uma base linear.
   - Brotato e Rogue Tower usam crescimento linear ou em degraus.
   - Bloons guarda o multiplicativo forte para depois do fim da campanha.

   O padrão é crescer rápido nas primeiras rodadas, enquanto o poder do jogador também cresce rápido, e depois crescer de forma linear ou com um multiplicador moderado.
2. **Quantidade e força por inimigo.** No início a dificuldade vem da **quantidade** (Thronefall multiplica cerca de 30 vezes o número de inimigos) e da **variedade** (um tipo novo a cada poucas rodadas). A força por inimigo cresce devagar e linearmente (Brotato). Elites resolvem o teto de entidades na tela: em vez de mais corpos, menos inimigos mais fortes (Thronefall junta 6 em 1 elite; RoR2 cobra 6 vezes o custo).
3. **Orçamento em vez de lista fixa.** Gerar a onda com um orçamento de pontos e uma tabela de custos (Thronefall, RoR2) facilita o balanceamento. Ligar esse orçamento à economia esperada do jogador evita ondas impossíveis ou triviais.
4. **Pausas e picos.** O formato serrilhado é observável: Thronefall tem uma onda quase vazia antes da final; Brotato tem picos fixos nas ondas 11/12, 14/15 e 17/18 com um inimigo enfraquecido no primeiro. Não achei fonte primária que defina "rodada de respiro" como regra. É um padrão visto nos dados, não uma doutrina citada.
5. **Avisar o jogador.** Brotato mostra a próxima onda especial na loja, Kingdom mostra a fase da lua, Defender's Quest mostra tipo, número e ponto de entrada dos inimigos. Picos anunciados parecem justos; picos surpresa parecem trapaça.
6. **Espiral da morte.** Com vida do castelo persistente, um vazamento pode tornar a rodada seguinte impossível. Thronefall reconstrói tudo de graça, mas a economia perde um dia de renda. É um bom modelo de penalidade que não se acumula.

---

## (b) Duração da preparação e do combate

### Fatos

- **Brotato** *(wiki)*: a onda dura 20 s na onda 1 e ganha 5 s por onda até 60 s na onda 9. As ondas 10 a 19 duram 60 s e a onda 20 dura 90 s. Entre ondas, a loja e as melhorias **não têm cronômetro**. Fonte: https://brotato.wiki.spellsandguns.com/Waves
- **Thronefall** *(dev)*: os devs reclamaram que em Kingdom o jogador ficava ocioso à noite, por isso deram combate ativo ao herói durante a noite. Não achei números oficiais da duração do dia. Fonte: https://gamedeveloper.com/design/mastering-minimalism-and-layering-complexity-with-strategy-game-thronefall
- **Defender's Quest** *(dev, Lars Doucet)*: controle total do tempo (pausa com comandos e velocidades 1/4x, 1/2x, 1x, 2x e 4x). O jogador deve sentir que teve "todo o tempo do mundo", e a falha deve parecer culpa dele. Fonte: https://gamedeveloper.com/design/optimizing-tower-defense-for-focus-and-thinking---defender-s-quest
- **9 Kings** *(wiki)*: 33 rodadas por run, e a batalha final permite jogar todas as cartas da mão. Fonte: https://9kings.wiki.gg/wiki/Events
- **They Are Billions** *(fraca)*: ondas a cada cerca de 12 dias de jogo, ou seja, a fase de construção é muitas vezes mais longa que o ataque.

### Síntese

1. Nos jogos analisados, o tempo de construção ou decisão costuma ser **igual ou maior** que o tempo de combate, e muitas vezes **não tem cronômetro** (Brotato, Thronefall, 9 Kings). O nosso jogo tem Preparação **com** cronômetro, o que é mais raro no gênero. Por isso o cronômetro precisa ser generoso no começo e acompanhar a quantidade de coisas para fazer.
2. Brotato mostra um padrão útil: **o combate começa curto e cresce até um platô**, com a rodada do chefe 1,5 vez mais longa. Isso ensina o ritmo sem cansar.
3. Conta para o nosso jogo: 15 rodadas em 20 a 30 min dão **80 a 120 s por rodada**, somando Preparação, Cerco e Escolha de carta.
4. Opção inferida, sem fonte: deixar o jogador **chamar a onda mais cedo**, talvez com bônus de ouro pelo tempo não usado. Isso preserva o cronômetro e atende quem joga rápido, no espírito do controle de tempo de Defender's Quest.

---

## (c) Regras de oferta de recompensas

### Fatos

**Slay the Spire: recompensa de cartas** *(código: reimplementações que citam o código Java original)*
- São oferecidas **3 cartas**, e **nunca há duplicata dentro da mesma oferta** (a carta é sorteada de novo até ser diferente). Pular a recompensa é permitido.
- Combate normal: 3% rara, 37% incomum, 60% comum. Elite: 10% rara, 40% incomum, 50% comum. A loja usa 9% de chance de rara.
- **Mecanismo de pena (pity).** Um deslocamento começa em +5, o que deixa a chance de rara negativa no início. Cada carta **comum** sorteada reduz o deslocamento em 1 (ou seja, +1 ponto percentual na chance de rara), até o limite de −40 (+40 pontos). Sortear uma rara volta o deslocamento para +5. O efeito vale entre recompensas, não só dentro de uma.
- Chance de a carta vir melhorada: 0% no ato 1, 25% no ato 2 e 50% no ato 3 (metade disso a partir da Ascensão 12).
- Fontes: https://github.com/gamerpuppy/sts_seed_search/blob/master/sts_events.cpp e https://github.com/StS-Apotheosis/Apotheosis (`crates/sts-engine/src/dungeons/abstract_dungeon.rs` e `crates/sts-engine/src/rooms/mod.rs`)
- *(dev, via resumos da GDC 2019)*: as métricas principais eram a **taxa de escolha** de cada carta quando oferecida e a **presença em decks vencedores**. O objetivo era dar um propósito a cada carta, tornando todas viáveis sem torná-las iguais. Fonte: https://gdconf.com/news/learn-slay-spires-successful-metrics-driven-approach-game-balancing-gdc-2019

**Vampire Survivors: subida de nível** *(wiki)*
- São oferecidas 3 opções únicas, às vezes 4 (a chance depende da Sorte). Cada item tem um peso de raridade, e a chance é `peso / soma dos pesos`. O sorteio é sem repetição.
- **Viés para o que o jogador já tem.** Se o inventário não está cheio, o jogo tenta primeiro, duas vezes, oferecer itens que o jogador já possui (com chance afetada pela Sorte).
- **Sem ofertas mortas.** Com 6 armas ou 6 passivos, itens novos param de aparecer. Itens no nível máximo nunca aparecem. Quando nada pode ser ganho, a oferta vira ouro ou cura.
- Reroll, Pular e Banir são compráveis e limitados. Banir remove um item das ofertas pelo resto da run. Reroll e Pular somem com o inventário cheio.
- Fonte: https://vampire.survivors.wiki/w/Level_up

**Brotato: loja entre ondas** *(wiki)*
- A loja tem até 4 itens. A chance de cada tier cresce por onda, com onda mínima e teto:
  - tier 2: a partir da onda 2, +6% por onda, máximo 60%;
  - tier 3: a partir da onda 4, +2% por onda, máximo 25%;
  - tier 4: a partir da onda 8, +0,23% por onda, máximo 8%.
  - Exemplo na onda 10 com Sorte 0: 46% / 40% / 13,3% / 0,7%.
- A Sorte multiplica essas chances, respeitando o teto.
- **Garantias no início.** Nas ondas 1 e 2 a loja garante 2 armas e 2 itens. Nas ondas 3 a 5 garante pelo menos 1 arma. Nas ondas 1 a 5 há viés para armas da mesma classe que o jogador já tem.
- **Preço do reroll:**
  - incremento = `floor(0,4 × onda)` (mínimo 1);
  - primeiro reroll = `floor(0,75 × onda) + incremento`;
  - cada reroll seguinte na mesma loja soma mais um incremento;
  - o preço volta ao início em cada loja;
  - reroll grátis ao comprar os 4 itens.
- **Trava.** Travar itens é grátis e ilimitado; o item travado passa para a próxima loja sem inflação de preço.
- Não há mecanismo de pena.
- Fonte: https://brotato.wiki.spellsandguns.com/Shop

**Balatro** *(wiki)*
- Coringas aparecem com 70% comum, 25% incomum e 5% raro. Lendários nunca aparecem na loja.
- Não aparece duplicata de um coringa que já está na tela. Se a raridade se esgota, entra um coringa básico no lugar.
- Fonte: https://balatrowiki.org/w/Jokers

**9 Kings: Mercador** *(wiki)*
- Reroll custa 10 de ouro, +10 a cada uso. Comprar uma carta custa 30, +15 a cada compra.
- Fonte: https://9kings.wiki.gg/wiki/Events

**Rogue Tower** *(patch note do dev, via busca)*
- A raridade e o nível das cartas ficaram mais aleatórios. Antes o nível máximo era limitado pela onda; agora uma carta de nível 4 pode aparecer na onda 1, embora seja rara.
- Fonte: https://steamdb.info/patchnotes/15091741

**Hades** *(fraca)*
- Bênçãos Duo e Lendárias só são oferecidas se o jogador já tiver bênçãos específicas dos deuses envolvidos. É direcionamento de sinergia por pré-requisito.
- Não encontrei as porcentagens base de raridade em fonte confiável.
- Fonte: https://primagames.com/gaming/hades-guide-legendary-heroic-duo-boons

### Síntese

1. **3 opções sem duplicata** é o padrão dominante (Slay the Spire, Vampire Survivors). Uma 4ª opção funciona como recompensa rara ou efeito de Sorte.
2. **Raridade.** A raridade alta fica entre 3% e 10% por slot (Slay the Spire 3% normal e 10% elite, Balatro 5%) e sobe em encontros difíceis (elite ou chefe) e com o avanço da run (Brotato por onda, Slay the Spire com cartas melhoradas por ato).
3. **Pena aditiva e reiniciável.** O modelo de Slay the Spire (+1 ponto por comum, volta ao início na rara, teto) garante que o jogador não passe muito tempo sem ver uma rara, sem que isso fique visível.
4. **Ofertas mortas são filtradas na origem.** Vampire Survivors não oferece itens no máximo nem novos com o inventário cheio, e tem alternativa de ouro ou cura. Balatro não repete o que está na tela. Hades exige pré-requisitos. A regra comum é **só oferecer o que pode ter efeito agora**, e quando nada serve, oferecer um recurso genérico.
5. **Direcionamento de sinergia** acontece de três jeitos: viés para o que o jogador já tem (Vampire Survivors tenta oferecer itens do inventário; Brotato favorece a classe de arma atual no início), pré-requisitos (Hades) e ferramentas do jogador (banir e travar).
6. **Variedade garantida** é aplicada principalmente no **início** (Brotato garante armas e itens nas primeiras ondas) e depois deixada ao acaso.
7. **Reroll** tem custo crescente dentro da mesma oferta e volta ao início a cada nova oferta (Brotato, 9 Kings), ou é um recurso limitado por run (Vampire Survivors). Pular costuma dar uma compensação pequena.

---

## Recomendações para o nosso jogo

Valores iniciais para playtest, derivados da síntese acima. Não são números de nenhum jogo específico.

**Ritmo da rodada (alvo de cerca de 25 min em 15 rodadas)**
- Preparação: 60 s na rodada 1, depois 50 s nas rodadas 2 a 14 e 60 s antes do chefe. Botão "chamar onda", que converte o tempo restante em ouro (ex.: 1 ouro a cada 5 s).
- Cerco: começa em cerca de 25 s e ganha cerca de 5 s por rodada até um platô de cerca de 60 s na rodada 8. A rodada 15 (chefe) dura cerca de 90 s ou até o chefe morrer. Somando Preparação (cerca de 770 s), Cerco (cerca de 790 s) e 14 Escolhas de carta de cerca de 10 s, o teto fica em cerca de 28 min. Quem usar "chamar onda" deve fechar a run em 22 a 25 min.

**Curva das Ondas (orçamento de pontos)**
- Cada inimigo tem custo em pontos, e a elite custa 5 a 6 vezes o normal (4x vida, 2 a 3x dano).
- Orçamento `P(r)`: `P(1) = 10`, multiplicado por 1,30 por rodada até a rodada 7 (cerca de 48), e depois +8 por rodada até a rodada 14 (cerca de 104). Rodada 15: chefe mais cerca de 60% de `P(14)` em escolta.
- Validar `P(r)` contra a economia esperada: simular um jogador que gasta cerca de 50% em defesa e conferir que o valor de defesa acumulado fica entre 1,0 e 1,3 vezes `P(r)`.
- Vida por inimigo: +6% linear por rodada sobre a base (rodada 15 com cerca de 1,85x). A maior parte do crescimento vem de quantidade e de tipos novos. Um tipo novo de inimigo a cada 2 ou 3 rodadas, e ondas de tipo único de vez em quando, para testar uma defesa específica.
- Picos e pausas:
  - rodadas 5 e 10 de elite, com cerca de 1,2 vezes `P(r)` e anúncio na Preparação;
  - rodadas 6 e 11 de pausa, com cerca de 0,8 vezes `P(r)`;
  - rodada 14 um pouco mais leve antes do chefe.
- Teto de inimigos vivos (ex.: 80). Acima disso, agrupar em elites.
- Contra a espiral da morte: dano ao castelo limitado por rodada (ex.: no máximo 25% da vida máxima) ou uma pequena cura do castelo a cada 5 rodadas.

**Escolha de carta**
- 3 cartas, sem duplicata, pular permitido (dá cerca de 15 de ouro).
- Variedade: nas rodadas 1 a 3, uma carta de cada tipo (Melhoria, Desbloqueio, Poder). Depois disso, sorteio livre com no máximo 2 cartas do mesmo tipo.
- Raridade por slot: 65% comum, 30% incomum, 5% rara. Rodadas de elite: 50% / 40% / 10%. Depois do chefe não há carta.
- Pena de raridade no estilo de Slay the Spire: começa em −5 pontos, +1 ponto por comum sorteada, teto de +25, e volta ao início ao sair uma rara.
- Filtro de oferta morta:
  - nunca oferecer Desbloqueio já obtido;
  - nunca oferecer Melhoria para tropa ou construção que o jogador não tem nem pode ter;
  - se o conjunto válido acabar, a carta reserva é "ouro" ou "reparar castelo".
- Sinergia: peso ×2 para cartas cujas etiquetas coincidem com as tropas ou construções do jogador. Melhorias avançadas exigem uma Melhoria anterior da mesma linha.
- Reroll: 1 grátis por run, depois 10 de ouro, +10 a cada uso na mesma Escolha de carta; o preço volta ao início na rodada seguinte.
- Métrica para playtest: registrar a taxa de escolha de cada carta e a presença em runs vencedoras, como Slay the Spire fazia.
