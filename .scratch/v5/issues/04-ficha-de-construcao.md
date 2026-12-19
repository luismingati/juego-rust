# 04: Ficha de Construção

**What to build:** parado com o mouse sobre uma construção, o jogador vê a Ficha dela:
- tipo, Nível e Especialização;
- os efeitos recebidos, somados por atributo, com a origem e a contagem (ex.: "Dano +50% Forja ×2", "Tropas +2 Alojamento, Recrutamento");
- os Lotes de onde vêm os efeitos ficam destacados no Tabuleiro.

Entram os Decretos que mudam o Esquadrão ou a construção (Recrutamento, Vanguarda, Fúria, Pacto de sangue, Morte explosiva, Mártires). Os de economia ficam fora. Os números da Ficha são sempre os mesmos aplicados na Batalha.

**Blocked by:** 03 (Ficha de Melhoria)

**Status:** ready-for-agent

- [ ] Função pura que monta a Ficha de uma construção a partir do Tabuleiro, dos Decretos e do `Balance`: identidade e efeitos agrupados por atributo, com soma, origens, contagem e Lotes de origem; testes
- [ ] A soma reaproveita o mesmo cálculo de bônus de Melhoria que alimenta o Esquadrão e a Torre; teste que confere Ficha e bônus aplicado iguais
- [ ] Decretos de economia (Espólio de guerra, Usura) ficam fora; teste
- [ ] Destaque dos Lotes de origem
- [ ] A Ficha tem espaço para Aprimoramento e Lendária, que aparecem quando existirem (05, 09, 10)
- [ ] Demo `sheet` (construção recebendo várias Melhorias e um Decreto)
