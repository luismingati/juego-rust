# 04: Ficha de Construção

**What to build:** parado com o mouse sobre uma construção, o jogador vê a Ficha dela:
- tipo, Nível e Especialização;
- os efeitos recebidos, somados por atributo, com a origem e a contagem (ex.: "Dano +50% Forja ×2", "Tropas +2 Alojamento, Recrutamento");
- os Lotes de onde vêm os efeitos ficam destacados no Tabuleiro.

Entram os Decretos que mudam o Esquadrão ou a construção (Recrutamento, Vanguarda, Fúria, Pacto de sangue, Morte explosiva, Mártires). Os de economia ficam fora. Os números da Ficha são sempre os mesmos aplicados na Batalha.

**Blocked by:** 03 (Ficha de Melhoria)

**Status:** done

- [x] Função pura que monta a Ficha de uma construção a partir do Tabuleiro, dos Decretos e do `Balance`: identidade e efeitos agrupados por atributo, com soma, origens, contagem e Lotes de origem; testes
- [x] A soma reaproveita o mesmo cálculo de bônus de Melhoria que alimenta o Esquadrão e a Torre; teste que confere Ficha e bônus aplicado iguais
- [x] Decretos de economia (Espólio de guerra, Usura) ficam fora; teste
- [x] Destaque dos Lotes de origem
- [x] A Ficha tem espaço para Aprimoramento e Lendária, que aparecem quando existirem (05, 09, 10)
- [x] Demo `sheet-building` (construção recebendo várias Melhorias e um Decreto); a `sheet` continua sendo a da Forja

**Notas da implementação:**
- `building_sheet` em `board/sheet.rs` devolve `BuildingSheet` (tipo, Nível, Especialização, campos `refinement`/`legendary` hoje sempre `None`, efeitos e Lotes de origem); `LotSheet::Building` entra em `lot_sheet`, que agora recebe os `Decrees`.
- Efeitos agrupados por `SheetAttribute`; as origens contam repetições ("Forja ×2"). Os totais das Melhorias vêm de `upgrade_boost` e os de Tropas de `houses_around` + Recrutamento, os mesmos usados por `squad_for`/`recruited`; teste confere com o Esquadrão.
- Torre só lista Melhorias de ataque (`benefits_from`) e nenhum Decreto; Mártires só aparece no Monastério. Decretos de economia nunca entram.
- Lotes de origem vão em `marked` (contorno), sem `area`. `upgrade_sources` em `influence.rs` devolve Lote e tipo de cada Melhoria que alcança o Lote.
- Painel passou a ter até 12 linhas; demo `sheet-building` (Quartel nível 2 com 2 Forjas, Altar, Alojamento, Recrutamento e Fúria).
