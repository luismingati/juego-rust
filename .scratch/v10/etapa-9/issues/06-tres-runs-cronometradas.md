# 06: Três runs cronometradas até a Vitória

**What to build:** confirmar com pessoas que a run chega à Vitória em 15 a 25 minutos.

**Blocked by:** 03 (Dificuldade e Reinado na faixa da v9), 04 (Textos e nomes consistentes nas telas novas)

**Bloqueio externo:** nenhum

**Área de código:** nenhuma; só o calendário da Audiência em `rounds`, se o dia 13 sair.

**Status:** ready-for-human

- [ ] Três runs que chegaram à Vitória, com o tempo de cada uma anotado
- [ ] A mediana das três é de no máximo 25 minutos
- [ ] As notas dizem se a Audiência do dia 13 ficou ou saiu
- [ ] Mediana abaixo de 15 minutos é anotada e levada ao Luis; nada muda sozinho

## Passo a passo

1. Prepare um Perfil separado, para não mexer no seu:
   ```sh
   git pull
   cargo build --release
   cp .scratch/v10/etapa-9/perfil-conferencia.txt /tmp/perfil-tempo.txt
   JUEGO_PROFILE=/tmp/perfil-tempo.txt cargo run --release
   ```
2. No Conselho, escolha a Casa que quiser, com a regra original, Brasão 0 e sem Provação.
3. Ligue o cronômetro ao clicar em "Começar". Jogue no seu ritmo: leia as cartas, aceite um Presságio e responda às Audiências. Use a velocidade de Batalha que usaria sempre.
4. Pare o cronômetro quando a tela de Vitória aparecer. Anote o tempo, a Casa, o Presságio, a velocidade usada e quanto durou a Audiência do dia 13, se der.
5. Run perdida não conta para as três. Anote o dia da derrota e comece outra.
6. Com três Vitórias, pegue o tempo do meio. De preferência, jogam pelo menos duas pessoas.
   - **Até 25 min**: marque os critérios e feche o ticket.
   - **Mais de 25 min**: peça ao Claude: "No ticket 06 da etapa 9 da v10, tire a Audiência do dia 13 (as do dia 3, 8 e do Reinado ficam), com GDD e testes". Depois faça mais três runs.
   - **Ainda mais de 25 min**: pare. A decisão volta para o Luis.
