# 05: A Audiência abre, com o Mercador

**What to build:** nas rodadas 3, 8 e 13, o Planejamento começa com um visitante. A tela mostra os dois Pactos inteiros, com ganho e custo, e deixa ver a Onda do dia e o Tabuleiro. O jogador aceita um ou recusa. O primeiro visitante é o Mercador, com os dois Pactos dele.

**Blocked by:** 01 (Fila única de escolhas); 02 (Registro de efeitos da run)

**Bloqueio externo:** nenhum

**Área de código:** rounds, ui, cards (Mão), economy, bot, debug

**Status:** done

- [x] A Audiência entra na fila antes do Traço permanente e trava qualquer ordem do Planejamento até a resposta
- [x] Abre nas rodadas 3, 8 e 13; o Reinado e os dias ocupados ficam para o ticket 06
- [x] O catálogo de visitantes tem nome, arte, os dois Pactos com textos de ganho e custo e, para cada Pacto, uma função pura que diz se ele cabe no estado atual
- [x] Pacto que não cabe não aparece; visitante sem nenhum Pacto possível não entra no sorteio e continua disponível. Pacto ainda não feito conta como o que não cabe, para os outros tickets entrarem em qualquer ordem
- [x] O visitante e tudo o que ele sorteia são decididos ao abrir. O mesmo não volta na run; quando todos já tiverem vindo, a lista recomeça. Sem visitante possível, a Audiência daquele dia não abre e nada trava
- [x] A tela não cobre a prévia da Onda nem o Tabuleiro, ou tem como afastá-la para ver os dois sem responder
- [x] Recusar fecha a tela sem mudar ouro, castelo, Mão nem Onda
- [x] **Mercador, Pacto 1**: paga 60 de ouro, e a Mão do Planejamento seguinte traz 2 Raras. Só cabe com 60 de ouro
- [x] As 2 Raras seguem a regra da Rara garantida: completam as que já vieram até 2, não ocupam o lugar da Lendária, somem na troca de Mão e, faltando Raras úteis, vem o que houver. Se a carta de Facção da etapa 3 já existir, ela entra antes delas
- [x] **Mercador, Pacto 2**: recebe 80 de ouro, e trocar a Mão custa o dobro por 3 rodadas, contando a do dia
- [x] O bot responde desde já: a aleatória sorteia entre os Pactos possíveis e a recusa; a gulosa e a poupadora recusam. A mesma seed dá a mesma run
- [x] Cenários no `Sim`: abre no dia 3, trava, recusa sem mudar nada; cada Pacto com ganho e custo; o preço da troca volta ao normal no 4º dia; não abre no dia 4
- [x] Demo `audience`, com os dois Pactos do Mercador, entra na lista do `CLAUDE.md`
- [ ] GDD: regra geral da Audiência e a linha do Mercador vão para a seção definitiva; Audiência e Pacto saem de "Planejado" no glossário

## Notas

- A arte do visitante é um dos avatares do Tiny Swords.
- "Ver o reino" encolhe a tela numa faixa no topo; "Voltar à Audiência" abre de novo, com a mesma oferta.
- O Pacto sem alvo é aceito no clique da carta; o Pacto com alvo pede confirmação no fim.
- A Audiência é conferida ao entrar no Planejamento, depois da entrega do prêmio do Espólio.
- O GDD e o glossário entram na passada de documentos do fim da etapa.
