# 16: Decreto Alicerces e a marca no Lote

**What to build:** um Decreto Incomum novo, de 35 de ouro: a construção jogada num Lote que já teve uma Demolição entra um nível acima. Uma marca no Tabuleiro mostra onde reconstruir.

**Blocked by:** 02 (Demolir uma construção pelo painel), 04 (Cantos fixos do Lote), 14 (Fincada)

**Bloqueio externo:** nenhum

**Área de código:** cards (catálogo, Decretos), board (Lote, sprites, Ficha)

**Status:** ready-for-agent

- [ ] Uma Demolição de algo que já lutou marca o Lote, e não o conteúdo, para sempre. A marca existe mesmo sem o Decreto, fica no Lote ao mover e continua no lugar certo quando o Tabuleiro expande
- [ ] Com o Decreto ativo, a construção jogada num Lote vazio marcado entra um nível acima por cópia, e soma com a Fincada, sem passar do nível 3. As escolhas dos níveis alcançados abrem na hora
- [ ] O nível a mais é grátis e não entra no registro de ouro pago. Subir o nível de uma construção já no Lote e jogar Melhoria não mudam
- [ ] A marca aparece no lugar reservado só com o Decreto ativo e some na Batalha. A Ficha diz a regra, também com o Lote vazio
- [ ] Ao mirar um Lote marcado, a carta diz em que nível a construção vai entrar
- [ ] A demo `board-marks` ganha as marcas dos Alicerces, no caso mais cheio
- [ ] A carta entra no catálogo com Raridade, preço e Arquétipo de Morte
- [ ] Cenários no `Sim`: entrada no nível 2; duas cópias; Alicerces e Fincada param no 3; Decreto comprado depois da Demolição; Tabuleiro expandido
- [ ] GDD atualizado com a carta e a marca
