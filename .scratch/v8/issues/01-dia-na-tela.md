# 01: "Dia" na tela

**What to build:** o jogador passa a ver "Dia 12" em todo lugar que hoje mostra "Rodada": topo, prévia da Onda, Espólio, Conselho, telas finais, cartas, Relíquias, Poderes e marcos das Casas. A troca é só de texto; código, specs, relatório do bot e glossário continuam com Rodada.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] O topo mostra "Dia N", sem "/15"
- [x] Nenhum texto mostrado ao jogador usa "rodada", inclusive descrições de Relíquias, Aprimoramentos, Poderes e marcos
- [x] As frases concordam com "dia" (gênero, "próximo dia", "a cada dia")
- [x] A tela final e o Conselho mostram dias ("Dias sobrevividos", "Maior dia")
- [x] Testes que fixam os textos atualizados; seção de interface do GDD atualizada

## Notas da implementação

- `planning_label` recebe só a rodada; `round_label` saiu, porque só ela a usava. O título da escolha no Espólio virou a função pura `enemy_title`.
- A tela final mostra "Dias sobrevividos 6/15": o ticket só tira o "/15" do topo. O ticket 03 decide o que fazer com a meta quando o Reinado passar da rodada 15.
- O relatório do bot e as mensagens de asserção dos testes continuam com "rodada".
