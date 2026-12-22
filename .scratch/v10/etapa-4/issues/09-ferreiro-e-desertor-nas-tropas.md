# 09: Pactos de tropas e Poderes: Ferreiro e Desertor

**What to build:** um Pacto muda as tropas para sempre, e o outro dá um Poder em troca de usos na Batalha do dia.

**Blocked by:** 05 (A Audiência abre, com o Mercador)

**Bloqueio externo:** nenhum

**Área de código:** units, board (atributos e Ficha), cards (Poderes), ui (Poderes)

**Status:** done

- [x] **Ferreiro, Pacto 2**: as tropas têm +10% de dano e −10% de vida, para sempre
- [x] O efeito é um multiplicador, junto dos Decretos, e aparece na Ficha com o nome do Pacto; Torres não recebem
- [x] **Desertor, Pacto 2**: um Poder aleatório grátis, e todos os Poderes têm 1 uso a menos na Batalha do dia, inclusive o que acabou de chegar
- [x] O Poder é sorteado ao abrir e aparece na oferta, só entre os que podem ser recebidos: com os espaços cheios, só um que o jogador já tem, que é reforçado como na carta repetida. Ninguém precisa descartar
- [x] O uso a menos nunca passa de zero, conta depois da Relíquia que dá uso extra, aparece no botão do Poder já no Planejamento e volta ao normal no dia seguinte
- [x] O Poder nasce do mesmo sorteio e das mesmas regras de carta útil da Mão, sem Selo
- [x] Cenários no `Sim`: dano e vida das tropas antes e depois do Pacto; Poder novo, usos a menos na Batalha e usos normais na seguinte
- [x] Teste puro: com os espaços cheios, o sorteio só traz um Poder que o jogador já tem
- [ ] GDD: as duas ofertas vão para a tabela definitiva

## Notas

- A Têmpera quente é uma fonte da camada de multiplicadores, ao lado das Obras, com o nome do Pacto na Ficha. Torres não recebem.
- O Poder roubado e o uso a menos entraram junto da Audiência, no lote do ticket 05.
- O GDD e o glossário entram na passada de documentos do fim da etapa.
