# Catálogo de unidades

Type: grilling
Status: resolved

## Question

Qual o papel, os atributos (vida, dano, alcance, velocidade) e o custo de cada unidade do MVP (Peão, Guerreiro, Arqueiro, Lanceiro, Monge)? Onde cada uma é treinada? O peão luta ou foge durante o Cerco?

## Answer

**Papéis**

| Unidade | Papel | Treinada em | Disponibilidade |
|---|---|---|---|
| Peão | Coleta e constrói. Não luta: foge sozinho para o castelo quando um inimigo se aproxima, fica protegido lá e volta ao trabalho quando o perigo passa. Pode morrer se for pego no caminho. | Castelo | Inicial |
| Guerreiro | Linha de frente corpo a corpo; muita vida, dano médio. | Quartel | Inicial (exige construir o quartel) |
| Lanceiro | Corpo a corpo com alcance maior; dano alto, vida média; o golpe atinge todos os inimigos em linha à frente. | Quartel | Desbloqueio da unidade |
| Arqueiro | Longo alcance; dano baixo a médio; pouca vida. Flecha teleguiada que sempre acerta; some se o alvo morrer no caminho. | Arquearia | Desbloqueio da construção |
| Monge | Não ataca. Cura o aliado ferido mais próximo dentro do alcance, a qualquer momento. Só cura unidades, nunca construções. | Monastério | Desbloqueio da construção |

**Regras**
- Atributos: vida, dano, alcance, intervalo entre ataques, velocidade de movimento. Sem armadura, crítico ou esquiva no MVP.
- Sem tabela de vantagens entre tipos; os papéis emergem de alcance, vida e dano.
- Sem fogo amigo.
- Treino: fila por construção, com tempo de treino; custo pago ao enfileirar e devolvido ao cancelar; vale na Preparação e no Cerco.
- Custo: só ouro, para todas as unidades. Ordem: Peão < Guerreiro < Arqueiro < Lanceiro ≈ Monge.
- Sem experiência ou níveis; cartas afetam todas as unidades do tipo, inclusive as existentes.
- Animações de defesa (Guerreiro_Guard, Lancer_*_Defence) só são usadas por cartas de Melhoria (ex.: guerreiro bloqueia parte do dano).

**Fatos dos assets**: nenhuma unidade tem animação de morte nem de dano recebido; o monge não tem animação de ataque; o peão só tem animações de ferramenta; o lanceiro tem ataque e defesa em 5 direções.

**Fica para o balanceamento**: valores dos 5 atributos e custos de cada unidade; tempos de treino.

**Efeitos em outros tickets**: Combate e IA desbloqueado. Catálogo de construções recebe quartel/arquearia/monastério como treinadores. Game feel ganha "como mostrar morte e dano sem animações próprias".
