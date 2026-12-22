# 11: Escolha do alvo, com o Esquadrão do Desertor

**What to build:** um Pacto pode pedir um alvo antes de valer. O jogador escolhe o Pacto, escolhe o alvo e confirma, ou volta para ver o outro Pacto. O primeiro a usar isso é o reforço do Desertor.

**Blocked by:** 03 (A Onda do dia pode mudar no Planejamento); 05 (A Audiência abre, com o Mercador)

**Bloqueio externo:** nenhum

**Área de código:** rounds, ui, board (Esquadrão e Ficha), bot, debug

**Status:** done

- [x] A Audiência aceita um Pacto com um ou mais passos de alvo; cada passo tem uma lista de alvos possíveis e um título
- [x] Os alvos previstos são: construção, Melhoria, Esquadrão, Selo, Facção, Traço e Decreto. Este ticket faz os que ficam no Tabuleiro, escolhidos no próprio Lote destacado, e deixa os outros em cartas
- [x] Nada é cobrado nem aplicado antes da confirmação; voltar mostra a mesma oferta, sem sortear de novo
- [x] Um Pacto só cabe se houver ao menos um alvo possível em cada passo
- [x] O bot aleatório sorteia também o alvo entre os possíveis
- [x] **Desertor, Pacto 1**: +2 tropas num Esquadrão à escolha, para sempre, e a Onda do dia vem com +30% de orçamento
- [x] As 2 tropas ficam na construção: acompanham a mudança de Lote, a subida de nível e a transformação em Lendária
- [x] Elas somam junto do Alojamento, antes de a Cidadela dobrar, dentro do limite de tropas em campo, e a Ficha as mostra com a origem
- [x] Cenários no `Sim`: aceitar, voltar e recusar sem efeito; aceitar com alvo e ver o Esquadrão maior e a Onda maior; mover a construção e manter as tropas; no dia seguinte a Onda vem com o orçamento normal
- [x] Demo `audience-target`, com a escolha do alvo no Tabuleiro, entra na lista do `CLAUDE.md`
- [ ] GDD: os passos da Audiência e a oferta do Desertor vão para a seção definitiva

## Notas

- Os alvos de construção, Melhoria e Selo entram com os tickets 15 e 16, que são os que usam.
- As 2 tropas ficam em `Construction.sworn_troops` e somam antes de a Cidadela dobrar.
- O GDD e o glossário entram na passada de documentos do fim da etapa.
