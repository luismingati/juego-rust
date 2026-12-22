# 04: Textos e nomes consistentes nas telas novas

**What to build:** uma passada por todas as telas da v10, para o jogador ver sempre o mesmo nome para a mesma coisa e textos que cabem no lugar. Também deixa pronto o Perfil que as pessoas vão usar no ticket 07.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** etapa 8, 20 (Medição da etapa 8)

**Encaixe:** etapas 1 a 8: as telas novas prontas, cada uma com a sua demo de `JUEGO_SCREENSHOT`.

**Área de código:** `ui`, `meta`, `board` e `cards` (textos), `core` (texto).

**Status:** ready-for-agent

- [ ] Uma captura de cada demo nova da v10 foi feita e olhada; as notas listam as demos conferidas e o que foi corrigido em cada uma
- [ ] Nenhum texto cortado, sobreposto ou cobrindo a Mão, inclusive no caso mais cheio de cada tela
- [ ] Todo nome visível na tela é o do `GLOSSARY.md`, e nenhum termo das listas "Evitar" aparece com o sentido proibido
- [ ] A regra escrita de cada Selo, Presságio, Pacto, carta de Facção, Embargo, Planta, Terreno, Obra e Provação diz o mesmo que o GDD
- [ ] Os números nesses textos vêm do balanceamento: mudar o número lá muda o texto, para os ajustes dos tickets 02 e 03 não deixarem texto velho
- [ ] O mesmo formato em todas as telas para ouro, porcentagem, prazo em dias e motivo de botão apagado
- [ ] `.scratch/v10/etapa-9/perfil-conferencia.txt` criado: todas as Casas liberadas com 3 vitórias cada, os 8 Presságios e as Provações abertos. O jogo abre com ele sem perder nada
- [ ] Nenhuma regra nem tela nova; `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando

## Observações

- Sem janela, use `JUEGO_OFFSCREEN=1 JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_DEMO=<demo> cargo run`.
