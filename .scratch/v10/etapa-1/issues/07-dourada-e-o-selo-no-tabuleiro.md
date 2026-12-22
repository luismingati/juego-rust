# 07: Dourada na construção e na Melhoria

**What to build:** a Mão passa a trazer cartas com Selo. O primeiro é a Dourada: a construção ou Melhoria jogada com ela rende 5 de ouro em cada Espólio, para sempre. Traz as regras que servem a todos os Selos: sorteio, encaixe, passagem ao subir o nível e Fusão.

**Blocked by:** 01 (Carta com Selo opcional na Mão e na Reserva)

**Bloqueio externo:** nenhum

**Área de código:** cards, board, economy, rounds (Espólio)

**Status:** ready-for-agent

- [ ] Uma função pura diz quais Selos cabem em cada carta, pela tabela do GDD. Cada Selo só entra no sorteio quando o efeito dele existe para aquele tipo de carta: neste ticket, só a Dourada em construções e Melhorias
- [ ] Cada carta sorteada para a Mão tem 8% de chance (número do `Balance`) de vir com um Selo, por igual entre os possíveis. Vale também para a Rara garantida e para a troca de Mão; a Lendária nunca tem Selo, e "Expandir território" não aceita a Dourada
- [ ] A construção e a Melhoria guardam o Selo, que acompanha o conteúdo ao mover, ao ser empurrado por outra construção e ao expandir o Tabuleiro
- [ ] Subir o nível com uma carta com Selo passa o Selo para a construção que não tem nenhum. Se ela já tem, a carta vale como normal: preço normal, só sobe o nível, e o Selo antigo fica
- [ ] A construção ou Melhoria transformada em Lendária mantém o Selo
- [ ] No Espólio, a Dourada paga depois do ouro da rodada e dos Juros, então não rende Juros no mesmo dia. Aparece como fonte própria no resumo e entra no ouro ganho da run e na Façanha
- [ ] O Espelho que copia uma Melhoria Dourada não rende ouro
- [ ] Cenários no `Sim`: preço e renda; duas Douradas somam; passagem para quem não tem e recusa para quem tem; mover, expandir e Fusão mantêm o Selo; a Reserva também
- [ ] Enquanto a tela não mostra Selos, o nome do Selo aparece ao menos no texto da carta e no painel do Lote
- [ ] A tabela de Selos, com a Dourada e as regras gerais, vai para a seção de Cartas do GDD; Selo sai de "Planejado" no `GLOSSARY.md`
