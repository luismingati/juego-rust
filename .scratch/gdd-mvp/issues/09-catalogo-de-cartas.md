# Catálogo de cartas

Type: grilling
Status: resolved
Blocked by: 02, 03, 04, 05

## Question

Qual a lista inicial de cartas do MVP (Melhorias, Desbloqueios e Poderes), com efeito de cada uma, e quais as regras de oferta (raridade, pesos, sem repetição, garantia de pelo menos um Desbloqueio cedo)? Como os Poderes são acionados e recarregam?

## Answer

### Regras

- **Tipos**: Melhoria (passiva e permanente; acumula até um máximo por carta), Desbloqueio (oferecido só até ser obtido), Poder (habilidade ativa com usos por rodada; escolher de novo aumenta os usos; máximo de 4 Poderes, o 5º exige descartar um) e Dádiva (efeito único aplicado na escolha; também é a carta reserva quando o conjunto válido se esgota).
- **Oferta**: 3 cartas diferentes; escolher 1, trocar a oferta (reroll) ou pular.
- **Raridade**: comum/incomum/rara com 65/30/5% por posição; 50/40/10% após rodadas de elite. Contador de azar escondido aumenta a chance de rara a cada comum sorteada e zera ao sair uma rara (referência: começa em −5 pontos, +1 por comum, teto +25).
- **Variedade**: rodadas 1–3 oferecem exatamente uma Melhoria, um Desbloqueio e um Poder; depois, sorteio livre com no máximo 2 cartas do mesmo tipo.
- **Filtro**: nunca oferecer carta para algo que o jogador não tem nem pode ter, nem Desbloqueio já obtido, nem Melhoria no máximo; cartas cujas etiquetas combinam com as unidades/construções do jogador têm peso ×2; algumas Melhorias exigem a anterior da mesma linha.
- **Reroll**: o primeiro da run é grátis; depois custa ouro, com preço crescente dentro da mesma Escolha de carta e que volta ao início na rodada seguinte. Pular dá um pouco de ouro.
- **Poderes**: usáveis a qualquer momento (Preparação ou Cerco); o jogador aciona o botão e, se necessário, escolhe o alvo no mapa; usos recarregam no início de cada Preparação.

### Catálogo (37 cartas)

**Desbloqueios** (todos comuns): Lanceiros (treino no quartel), Arquearia (construção), Monastério (construção).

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
| Esgrima | comum | Guerreiros +15% dano | 3 | — |
| Flechas de ferro | comum | Arqueiros +15% dano | 3 | Arquearia |
| Bênção | comum | Monges curam +30% | 3 | Monastério |
| Botas | comum | Tropas +10% velocidade | 2 | — |
| Recrutamento | comum | Treino 25% mais rápido | 2 | — |
| Escudos | incomum | Guerreiros bloqueiam 20% do dano (animação de defesa) | 2 | — |
| Lanças longas | incomum | Lanceiros com mais alcance e linha de golpe maior | 2 | Lanceiros |
| Arco longo | incomum | Arqueiros +20% alcance | 2 | Arquearia |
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
| Grito de guerra | comum | Tropas +30% dano e velocidade por 10 s |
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

**Fora do MVP**: cartas que exigem assets inexistentes (muralhas, unidades novas, montarias, magias com animação própria) e cartas de risco e recompensa.

**Fica para o balanceamento**: valores exatos dos efeitos, usos por rodada de cada Poder, preço do reroll, ouro por pular, quantidades das Dádivas.

**Efeitos em outros tickets**: Interface desbloqueada; precisa mostrar tipo e raridade das cartas, reroll com preço, opção de pular e barra de até 4 Poderes.
