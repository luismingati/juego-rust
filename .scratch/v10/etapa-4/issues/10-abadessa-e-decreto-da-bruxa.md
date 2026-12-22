# 10: Pactos de socorro: Abadessa e Decreto da Bruxa

**What to build:** curar o castelo num aperto ou ganhar um Decreto, pagando com uma Batalha mais difícil no mesmo dia.

**Blocked by:** 03 (A Onda do dia pode mudar no Planejamento); 05 (A Audiência abre, com o Mercador)

**Bloqueio externo:** nenhum

**Área de código:** rounds, units (cura), cards (Decretos), buildings (castelo)

**Status:** done

- [x] **Abadessa, Pacto 1**: cura o castelo inteiro, e os monges não curam na Batalha do dia. Só cabe com o castelo ferido
- [x] A trava é só da cura dos monges, com as Especializações e Doutrinas deles que curam; Altar, Cura divina e Mártires continuam. O ponto por onde a cura passa fica pronto para o Embargo Jejum da etapa 5
- [x] **Abadessa, Pacto 2**: Égide grátis, e a Onda do dia fica Profana. Não cabe se ela já for Profana ou estiver no limite de Traços
- [x] **Bruxa, Pacto 2**: um Decreto aleatório grátis, e a Onda do dia ganha 1 Traço sorteado, já mostrado na oferta. Não cabe sem Traço para somar
- [x] O Decreto vem do sorteio normal, com o peso de Arquétipo, e nunca é de Facção
- [x] A tela diz que o Decreto é sorteado e mostra qual veio depois de aceitar
- [x] A prévia da Onda mostra o Traço novo assim que o Pacto é aceito
- [x] Cenários no `Sim`: um por Pacto; os monges voltam a curar na Batalha seguinte, e a Onda seguinte vem sem o Traço
- [ ] GDD: as três ofertas vão para a tabela definitiva

## Notas

- A trava da cura dos monges vale também para a Relíquia caída, o Ofertório e o Relicário, que são cura dos monges.
- O Decreto que veio é contado num aviso no topo da tela.
- O GDD e o glossário entram na passada de documentos do fim da etapa.
