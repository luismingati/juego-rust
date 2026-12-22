# 16: Decreto Alicerces e a marca no Lote

**What to build:** um Decreto Incomum novo, de 35 de ouro: a construção jogada num Lote que já teve uma Demolição entra um nível acima. Uma marca no Tabuleiro mostra onde reconstruir.

**Blocked by:** 02 (Demolir uma construção pelo painel), 04 (Cantos fixos do Lote), 14 (Fincada)

**Bloqueio externo:** nenhum

**Área de código:** cards (catálogo, Decretos), board (Lote, sprites, Ficha)

**Status:** done

- [x] Uma Demolição de algo que já lutou marca o Lote, e não o conteúdo, para sempre. A marca existe mesmo sem o Decreto, fica no Lote ao mover e continua no lugar certo quando o Tabuleiro expande
- [x] Com o Decreto ativo, a construção jogada num Lote vazio marcado entra um nível acima por cópia, e soma com a Fincada, sem passar do nível 3. As escolhas dos níveis alcançados abrem na hora
- [x] O nível a mais é grátis e não entra no registro de ouro pago. Subir o nível de uma construção já no Lote e jogar Melhoria não mudam
- [x] A marca aparece no lugar reservado só com o Decreto ativo e some na Batalha. A Ficha diz a regra, também com o Lote vazio
- [x] Ao mirar um Lote marcado, a carta diz em que nível a construção vai entrar
- [x] A demo `board-marks` ganha as marcas dos Alicerces, no caso mais cheio
- [x] A carta entra no catálogo com Raridade, preço e Arquétipo de Morte
- [x] Cenários no `Sim`: entrada no nível 2; duas cópias; Alicerces e Fincada param no 3; Decreto comprado depois da Demolição; Tabuleiro expandido
- [x] GDD atualizado com a carta e a marca

## Notas

- O nível a mais só vale em Lote vazio, como diz a regra.
- O GDD, o GLOSSARY e a frase da demo no CLAUDE.md entram no lote de documentação do fim da etapa.
