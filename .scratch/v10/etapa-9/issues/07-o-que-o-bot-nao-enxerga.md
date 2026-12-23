# 07: O que o bot não enxerga

**What to build:** uma pessoa joga as partes que o bot não sabe julgar: Olhos vendados, as regras alternativas das Casas, Provação que o bot nunca venceu, e o prazer de jogar.

**Blocked by:** 03 (Dificuldade e Reinado na faixa da v9), 04 (Textos e nomes consistentes nas telas novas)

**Bloqueio externo:** etapa 8, 20 (Medição da etapa 8)

**Encaixe:** etapa 8: a lista das Provações com zero vitórias na medição do bot.

**Área de código:** nenhuma; ajuste de número vai para o ticket 08.

**Status:** ready-for-human

- [ ] Uma run com Olhos vendados, com nota de justo, fácil demais ou difícil demais
- [ ] Uma run com a regra alternativa de cada Casa (Ferro, Arco, Moeda e Fé), com a mesma nota
- [ ] Cada Provação sem vitória do bot jogada até ser vencida, ou com a nota de que parece impossível e por quê
- [ ] Resposta curta a três perguntas: que Selo, Pacto ou Presságio você escolheria sempre? Qual nunca? Que parte da run cansou?
- [ ] Cada problema anotado com o que mudar, separado em "número" (entra no ticket 08) e "regra ou tela" (fica para depois da v10)

## Passo a passo

1. Prepare um Perfil com tudo liberado, sem mexer no seu:
   ```sh
   git pull
   cargo build --release
   cp .scratch/v10/etapa-9/perfil-conferencia.txt /tmp/perfil-conferencia.txt
   JUEGO_PROFILE=/tmp/perfil-conferencia.txt cargo run --release
   ```
2. **Olhos vendados**: comece uma run no Brasão 0. Se ele não estiver entre os três Presságios do dia 1, feche o jogo e rode a última linha de novo, até aparecer.
3. **Regras alternativas**: no Conselho, aba Reino, escolha a Casa e troque para a regra alternativa. Faça uma run por Casa, no Brasão 0. Na Moeda, confira que nenhuma carta ou Pacto de Juros aparece.
4. **Provações**: veja nas notas da medição da etapa 8 quais ficaram com zero vitórias. Na aba Provações, escolha uma de cada vez, no Brasão 0. Se não houver nenhuma, anote isso e siga.
5. Vale ir até a Vitória ou a derrota; não precisa jogar o Reinado. As runs com a regra original deste ticket podem ser as mesmas do ticket 06.
6. Escreva as respostas neste arquivo.

## Para olhar com mais atenção

- **Sem volta**: para o bot, é o único acima do limite de 15 pontos (+15,6). Diga se a carta a mais por Mão parece sempre a melhor escolha. Se parecer, a saída é uma regra nova, porque o número já é o menor possível.
- **Provações**: o bot venceu as seis ao menos uma vez, de 7% (Reino de vidro) a 38,5% (Sem lei). Não há nenhuma pendente do passo 4. Sem lei quase não pesou para ele; diga se pesa para você.
- **Plantas e Vidente**: o bot não monta Plantas nem constrói para o Lote marcado, então a força das duas não foi medida.
- **Olhos vendados**: +5,0 pontos no bot, que não perde nada por não ver a Onda.
