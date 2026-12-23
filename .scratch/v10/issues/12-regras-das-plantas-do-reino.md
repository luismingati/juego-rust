# Regras das Plantas do reino

Type: grilling
Status: resolved
Blocked by: 03, 11

## Question

Já decidido no [Protótipo das Plantas](11-prototipo-das-plantas.md): a Guarnição pede o centro diferente dos quatro, Fileira e Praça dão 40%, a Fileira é só horizontal, e o contorno aparece ao formar e ao tocar. Falta ver se alguma regra a mais evita um Tabuleiro com maioria de Quartéis.

Quais são as Plantas do reino e como elas funcionam, depois do que o protótipo mostrou?

- O catálogo de desenhos e bônus, e se são visíveis desde o início ou descobertas.
- Se uma construção pode estar em duas Plantas, e se Plantas iguais se somam.
- O que conta no desenho: Melhoria, Lendária, construção com Selo, Espelho.
- Em que camada da conta o bônus entra: soma ou multiplicador (seção 6 do GDD).
- "2 níveis a mais" da Guarnição: só atributos, ou também Doutrina e Ápice?
- A Dádiva que sobe o nível de uma Planta: Raridade, efeito e quando é inútil.
- O que acontece ao mover, demolir ou expandir.

## Answer

As regras estão em "Plantas do reino", na [seção 12 do GDD](../../../docs/GDD.md). As decisões e os motivos:

- **Quatro Plantas**: entra o Pátio, que premia variedade. No 4×4 simulado, planejar rende 12% de força com ele e 6% sem.
- **Quartel**: sem regra a mais. Com cartas sorteadas, 1% das runs simuladas chega ao dia 15 com maioria de Quartéis, contra 5% sem Plantas.
- **A mesma Planta não se soma** na mesma construção: a do meio de quatro Praças ganharia +160%.
- **Trocas** no Monastério (cura) e na Torre (dano), porque monge não causa dano e Torre não tem vida.
- **Traçado régio** sobe o nível de um tipo de Planta, sem teto, e por isso serve no Reinado.
- A dúvida sobre Fusões saiu da névoa e virou o ticket [Fusões com o conteúdo novo](19-fusoes-com-o-conteudo-novo.md).

As medições estão em `prototipos/medicao/` (`r12.js` e `s12.js`), com a mesma conta simplificada do protótipo.
