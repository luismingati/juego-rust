# 02: Nível de luta separado do nível pago

**What to build:** cada construção passa a ter um nível de luta, usado em tudo o que é tropa, atributo e renda, separado do nível pago, usado em preço e escolhas. Neste ticket os dois são sempre iguais: é um prefactor para a Guarnição e nada muda no jogo.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** board, buildings, economy

**Status:** ready-for-agent

- [ ] Uma função pura dá o nível de luta de um Lote a partir do Tabuleiro, com um acréscimo que hoje é sempre zero
- [ ] Leem o nível de luta: tamanho do Esquadrão, vida, dano e cura das tropas, dano da Torre, renda do Mercado, tropas que o Alojamento dá, o dano de tropa usado pelas Doutrinas e os totais da Ficha
- [ ] Continuam no nível pago: preço do próximo nível, subir com carta, Aprimoramento, Especialização, Doutrina, Ápice, Ingredientes de Fusão, fita no Tabuleiro, resumo da run e relatório do bot
- [ ] O acréscimo respeita os limites: o Alojamento luta no máximo como nível 3, e a soma não estoura o maior nível possível
- [ ] Testes puros do nível de luta com acréscimo, no nível 1, no 3, acima do 3 e no Alojamento
- [ ] Nenhum teste atual de nível, Esquadrão, renda ou Ficha muda de resultado, e a mesma seed do bot dá a mesma run de antes
