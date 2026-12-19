# 05: Construir casa (Fundação e obra)

Spec: [MVP jogável](../spec.md)

**What to build:** Com um peão selecionado, a barra de comando embaixo mostra os botões de construir com custo (por enquanto só a casa). Ao escolher, uma prévia segue o cursor alinhada à grade, indicando se o local é válido (grama livre, sem construção, fonte ou unidade). Ao posicionar, a madeira é paga e nasce uma Fundação, que já bloqueia a passagem e tem pouca vida. Constroem os peões selecionados; sem seleção, o peão parado mais próximo; sem nenhum, a Fundação espera. Mais peões aceleram a obra. Cancelar a Fundação devolve a madeira. A casa concluída aumenta o limite de população. Esc cancela o posicionamento.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Teste unitário: validação de posicionamento (grama, sobreposição com construção, fonte e unidade, água).
- [ ] Teste de simulação: posicionar desconta a madeira; cancelar devolve; madeira insuficiente recusa.
- [ ] Teste de simulação: Fundação sem peões não progride; com dois peões termina mais rápido que com um.
- [ ] Teste de simulação: casa concluída aumenta o limite de população pelo bônus do balanceamento.
- [ ] Teste de simulação: unidades contornam a Fundação.
- [ ] No jogo, a prévia muda de cor conforme a validade e a casa usa uma das 3 variações visuais.
