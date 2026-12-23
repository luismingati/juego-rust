# 04: Textos e nomes consistentes nas telas novas

**What to build:** uma passada por todas as telas da v10, para o jogador ver sempre o mesmo nome para a mesma coisa e textos que cabem no lugar. Também deixa pronto o Perfil que as pessoas vão usar no ticket 07.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** etapa 8, 20 (Medição da etapa 8)

**Encaixe:** etapas 1 a 8: as telas novas prontas, cada uma com a sua demo de `JUEGO_SCREENSHOT`.

**Área de código:** `ui`, `meta`, `board` e `cards` (textos), `core` (texto).

**Status:** done

- [x] Uma captura de cada demo nova da v10 foi feita e olhada; as notas listam as demos conferidas e o que foi corrigido em cada uma
- [x] Nenhum texto cortado, sobreposto ou cobrindo a Mão, inclusive no caso mais cheio de cada tela
- [x] Todo nome visível na tela é o do `GLOSSARY.md`, e nenhum termo das listas "Evitar" aparece com o sentido proibido
- [x] A regra escrita de cada Selo, Presságio, Pacto, carta de Facção, Embargo, Planta, Terreno, Obra e Provação diz o mesmo que o GDD
- [x] Os números nesses textos vêm do balanceamento: mudar o número lá muda o texto, para os ajustes dos tickets 02 e 03 não deixarem texto velho
- [x] O mesmo formato em todas as telas para ouro, porcentagem, prazo em dias e motivo de botão apagado
- [x] `.scratch/v10/etapa-9/perfil-conferencia.txt` criado: todas as Casas liberadas com 3 vitórias cada, os 8 Presságios e as Provações abertos. O jogo abre com ele sem perder nada
- [x] Nenhuma regra nem tela nova; `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando

## Observações

- Sem janela, use `JUEGO_OFFSCREEN=1 JUEGO_SCREENSHOT=/tmp/shot.png JUEGO_DEMO=<demo> cargo run`.

## Notas

- **Demos conferidas em imagem**, em 1280×720, uma a uma: `ark`, `audience`, `audience-target`, `blindfold`, `board-marks`, `chronicles`, `codex`, `council`, `council-kingdom`, `council-trials`, `council-trials-locked`, `demolish`, `embargo`, `embargo-notice`, `faction-cards`, `mastery-unlock`, `new-legendaries`, `omen`, `omen-hud`, `pacts`, `plan-preview`, `plans`, `reign-works`, `row-hint`, `royal-copy`, `royal-design`, `seal-house`, `seals`, `second-dawn`, `seer-marks`, `seven-cards`, `spoils`, `spoils-drawer`, `spoils-embargo`, `spoils-fixed`, `terrains`, `trial-cards`, `trial-lawless`, `trial-lawless-elite`, `trial-scorched`, `trial-weight`, `troop-cap`, `turncoats`, `war` e `wide-spoils`.
- **Corrigido**:
  - `pacts`: a lista de Pactos cobria o castelo e o Tabuleiro; agora o texto quebra em linhas e fica na coluna dos Decretos.
  - `audience-target`: a faixa da escolha do alvo cobria metade do botão "Plantas do reino", que já estava desligado; o botão some enquanto uma escolha segura o Planejamento.
  - `codex`: o texto do Inferno encostava na borda do espaço; ficou mais curto.
  - `seal-house` e `royal-design`: os textos encostavam na borda das opções; as opções ficaram mais largas. `royal-copy`, que usa a mesma tela, foi conferida depois.
- **Formatos**: ouro é sempre "N de ouro" ("+85 de ouro" no Espólio); perda usa sempre o mesmo sinal de menos (−5, −20%); multiplicador é sempre "×N"; Rara com maiúscula em todo prêmio.
- **Números vindos do balanceamento**: as cartas novas da v10 tinham o número escrito no texto. Agora o texto do catálogo tem lacunas, e `card_text` as preenche com o `Balance`, na Mão, no Espólio, nas escolhas de Decreto, na Audiência e no Códice. Um teste confere que nenhuma lacuna sobra.
- **Fica como está**: na fita do Tabuleiro, Lendárias de nome comprido ("Fortaleza de ferro III", "Irmandade de armas III") saem em letra pequena, legíveis só com zoom; o nome inteiro está na Ficha. Com 8 cartas na tela, a carta com Selo, dica de Fusão e subida de nível ao mesmo tempo mostra a arte pequena, sem cortar texto. O bloco da Reserva fica por cima do canto do Tabuleiro 5×5, como já era na v9.
- **Perfil de conferência**: `perfil-conferencia.txt`, com 12 vitórias (3 por Casa), dia 20 e Brasão II vencido. Isso libera as quatro Casas, as duas regras e a carta de cada uma, os 8 Presságios e as Provações. Sem Relíquias nem Fusões descobertas, para as runs cronometradas partirem do normal.
