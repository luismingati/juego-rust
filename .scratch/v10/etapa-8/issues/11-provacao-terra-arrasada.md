# 11: Provação: Terra arrasada

**What to build:** em cada Espólio, a construção de maior nível perde 1 nível, até o mínimo de 1, e a tela diz qual foi.

**Blocked by:** 01: A run guarda Casa, regra e Provação

**Bloqueio externo:** etapa 5, 02 (A construção mais antiga)

**Área de código:** board, rounds (Espólio), ui (Espólio)

**Status:** done

- [x] O desempate usa a ordem de construção criada no ticket da etapa 5
- [x] No Espólio, depois do ouro e do relatório da Batalha, a construção de maior nível perde 1; no empate, a mais antiga
- [x] Com todas no nível 1, nada acontece; vale para qualquer tipo de construção, não para Melhorias
- [x] Aprimoramento, Especialização, Doutrina, Lendária e acumulados ficam e continuam agindo; recuperar o nível não reabre uma escolha já feita
- [x] O Ápice, que depende do nível 8 e não é escolha, apaga abaixo dele e volta com ele
- [x] A escolha ainda não feita segue a regra normal do nível: o Aprimoramento já oferecido fica; a Especialização e a Doutrina só voltam a ser pedidas quando o nível voltar
- [x] O preço do próximo nível é o do nível atual
- [x] O Espólio mostra qual construção perdeu nível e de quanto para quanto, sem cobrir o resto; se ela já saiu da tela, o Tabuleiro mostra o nível novo
- [x] Continua valendo no Reinado e não acontece na derrota
- [x] Cenários no `Sim`: tira um nível, nunca passa do 1, respeita o empate depois de mover e mantém a Especialização de uma construção que caiu para o nível 2
- [ ] GDD: a regra na seção definitiva

## Notas

- `seniority::leader` serve à relíquia da etapa 5 e a esta Provação.
- O relatório da Batalha no Espólio mostra o nível com que a construção lutou; a perda vem escrita embaixo do ouro.
