# Spec v10, etapa 2: Plantas e Terrenos

**Status:** ready-for-agent

**Precisa de:** etapa 1 (Demolição e cantos do Lote).

## Problem Statement

- **A posição só importa para as Melhorias.** Onde fica um Quartel em relação a outro não muda nada.
- **Expandir é só mais espaço.** Todos os Lotes são iguais, então a expansão não muda o plano.

## Solution

1. **Plantas do reino**: quatro desenhos no Tabuleiro que dão um bônus a quem está neles, visíveis desde a primeira run.
2. **Terrenos**: cada expansão traz dois Lotes especiais, que o jogador vê antes de comprar.
3. **Traçado régio**: uma Dádiva que sobe o nível de uma Planta.

As regras estão em "Plantas do reino", "Terrenos" e "Informação no Tabuleiro", na seção 12 do `docs/GDD.md`, que é a fonte do conteúdo.

## User Stories

### Plantas

1. Como jogador, quero que três construções iguais em linha formem a Fileira, para repetir uma construção ser um plano.
2. Como jogador, quero que quatro diferentes em quadrado formem a Praça, para variar também ser um plano.
3. Como jogador, quero que a Guarnição faça a do meio lutar 2 níveis acima, para montar uma peça central.
4. Como jogador, quero que o Pátio faça a Melhoria do meio contar duas vezes, para as Melhorias ganharem um lugar ideal.
5. Como jogador, quero consultar os quatro desenhos num botão perto do Tabuleiro, para não decorar nada.
6. Como jogador, quero ver todas as Plantas formadas contornadas enquanto esse painel está aberto, para achar as minhas.
7. Como jogador, quero ver antes de confirmar a Planta que uma jogada forma ou desfaz, para não quebrar uma sem querer.
8. Como jogador, quero essa prévia também ao mover, demolir e expandir.
9. Como jogador, quero uma marca de cor no canto do Lote e o contorno só ao passar o mouse, para o Tabuleiro continuar limpo.
10. Como jogador, quero que uma construção receba Plantas diferentes ao mesmo tempo, para buscar encaixes.
11. Como jogador, quero que nível, Selo e Lendária não mudem o desenho, para evoluir sem desfazer a Planta.
12. Como jogador, quero ver na Ficha o bônus de cada Planta, para entender o número.
13. Como jogador, quero a Dádiva Traçado régio, para investir na Planta que sustenta a minha build.
14. Como jogador, quero que o nível da Planta fique quando ela se desfaz, para reorganizar sem perder o investimento.
15. Como jogador, quero que o Traçado régio só apareça com uma Planta formada, para nunca vir inútil.

### Terrenos

16. Como jogador, quero ver apagados os Terrenos da próxima expansão, para decidir se vale pagar por ela.
17. Como jogador, quero tocar num Terreno e ler o efeito, também com o Lote vazio.
18. Como jogador, quero que o Bosque aumente o alcance de arqueiros e Torres.
19. Como jogador, quero que o Veio de ouro renda mais nos abates e no Mercado.
20. Como jogador, quero que o Pasto dê uma tropa a mais.
21. Como jogador, quero construir qualquer coisa num Terreno, mesmo sem aproveitá-lo, para o Lote nunca ficar travado.
22. Como jogador, quero que o Terreno continue lá depois de mover ou demolir, para planejar em volta dele.
23. Como jogador, quero ver o Terreno também durante a Batalha.

### Bot

24. Como desenvolvedor, quero no relatório quantas runs formaram cada Planta e a vitória delas, para ver o peso de cada uma.
25. Como desenvolvedor, quero a taxa de vitória pela quantidade de expansões, para ver se os Terrenos deixam expandir obrigatório.

## Implementation Decisions

- **Leitura das Plantas**: uma função pura recebe o Tabuleiro e devolve as Plantas formadas, com tipo e Lotes. Nada é guardado: cada consulta relê o Tabuleiro.
- **Regras do desenho**: a [demo de lógica das Plantas](../prototipos/plantas.html) já resolveu os casos de sobreposição e serve de referência.
  - Fileira: três ou mais iguais seguidas na horizontal, tomada na maior extensão.
  - Praça: quatro diferentes num 2×2.
  - Guarnição: as quatro da Cruz são iguais entre si e diferentes da do meio.
  - Pátio: uma Melhoria com quatro construções diferentes na Cruz. O Espelho não forma Pátio.
  - A mesma Planta conta uma vez só por construção.
- **Prévia**: compara as Plantas de antes com as de um Tabuleiro hipotético. Jogar, mover, demolir e expandir usam a mesma comparação.
- **Fileira e Praça** entram na soma de bônus, junto da Forja e da Muralha, e a Grande obra não as aumenta.
- **Guarnição** separa o nível de luta do nível pago. O nível de luta entra no tamanho do Esquadrão, nos atributos e na renda do Mercado. Preço, Aprimoramento, Especialização, Doutrina e Ápice continuam lendo o nível pago.
- **Pátio** aumenta a contagem da Melhoria no cálculo de Área de influência, no mesmo ponto da Gêmea. As duas se multiplicam.
- **Nível da Planta**: um valor por tipo, no estado da run, que volta a zero na run nova.
- **Terrenos**: sorteados no começo da run para as quatro expansões, dois por expansão e de tipos diferentes. Ficam na posição do Lote, separados do conteúdo, e nunca são apagados na run.
- **Bosque** entra na soma do Farol, **Pasto** na do Alojamento, antes de qualquer dobro. O **Veio** multiplica o ouro final do abate e a renda do Mercado.
- **Expansão**: a coluna ou linha nova entra depois das atuais, e as coordenadas dos Lotes não mudam. O Terreno guardado por coordenada continua no lugar certo.
- **Tela**: o botão "Plantas do reino" fica acima do Tabuleiro, à esquerda. O [Protótipo da informação no Tabuleiro](../prototipos/tabuleiro.html), versão A, é a referência visual.
- **Bot**: não procura Plantas nem Terrenos. Usa o Traçado régio na Planta formada com mais Lotes.
- Demos novas: `plans` (painel aberto com as quatro formadas), `plan-preview` (prévia antes de jogar) e `terrains` (Terrenos no Tabuleiro e apagados fora da borda).
- Cada ticket move a sua parte do GDD e do glossário para a forma definitiva.

## Testing Decisions

- **Um bom teste** verifica o que se vê no jogo ou o resultado de uma regra pura.
- **Cenários no `Sim`**:
  - três Quartéis em linha causam mais dano, e demolir o do meio tira o bônus na Batalha seguinte;
  - a Praça aumenta a vida das tropas e o dano da Torre;
  - a Guarnição aumenta o Esquadrão do meio sem mudar o preço do nível nem abrir escolha;
  - o Pátio dobra a Forja do meio em toda a área dela;
  - o Traçado régio sobe a Planta escolhida, e o nível fica depois de ela se desfazer;
  - a primeira expansão revela dois Terrenos diferentes, já conhecidos antes da compra;
  - o Veio paga mais por abate e nada com a Onda Miserável;
  - o Pasto soma antes de a Cidadela dobrar.
- **Funções puras**: leitura de cada Planta, na borda e com sobreposição; diferença entre dois Tabuleiros; sorteio dos Terrenos; nível de luta.
- **Prior art**: os testes de Área de influência, Espelho, Cidadela, níveis e expansão.

## Out of Scope

- Planta como Ingrediente de Fusão (etapa 7).
- Celeiro e Moenda no Pátio (etapa 3).
- Reino pequeno (etapa 6).
- Terreno no 3×3 inicial e Planta na vertical para a Fileira.

## Further Notes

- **Ordem sugerida**: leitura das Plantas com Fileira e Praça; nível de luta e Guarnição; Pátio; prévia e painel; Traçado régio; Terrenos; medição.
- **Risco**: o bot já escolhe a expansão em 81% das ofertas. Se vencer demais, ajustam-se primeiro os números dos Terrenos.
- **Medição e duração**: iguais às da etapa 1.
- **Decisões tomadas nesta spec, fora do grilling**: Gêmea e Pátio se multiplicam; o bot usa o Traçado régio na Planta com mais Lotes.
