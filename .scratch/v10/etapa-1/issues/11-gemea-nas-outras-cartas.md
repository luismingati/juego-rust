# 11: Gêmea em Decretos, Poderes, Dádivas e expansão

**What to build:** a Gêmea passa a sair em todos os tipos de carta: o Decreto vale por duas cópias, o Poder tem o dobro de usos, a Dádiva tem o efeito em dobro e "Expandir território" expande duas vezes.

**Blocked by:** 09 (Selos em Decretos e Poderes)

**Bloqueio externo:** nenhum

**Área de código:** cards (Decretos, Poderes, Dádivas, sorteio), ui (escolha da Cópia régia)

**Status:** done

- [x] Preço 50% maior, arredondado para cima, pela mesma função das outras cartas, mesmo que este ticket entre antes da Gêmea nas construções
- [x] O Decreto Gêmeo conta como duas cópias em tudo o que lê a contagem, inclusive o crescimento da Crônica de guerra e do Banco real
- [x] O Poder Gêmeo tem o dobro de usos por rodada, somando os usos extras de fora; repetir o Poder e descartar seguem as regras dos Selos em Poderes
- [x] O Baú de ouro e o Reparo do castelo dobram; a Cópia régia Gêmea dá duas cópias do Decreto escolhido, sem Selo
- [x] "Expandir território" só recebe a Gêmea se ainda couberem duas expansões. Se só couber uma quando ela for jogada, da Reserva, a carta fica recusada com o motivo
- [x] Cenários no `Sim` para cada tipo; função pura dos Selos possíveis com Tabuleiro 3×3, 5×4 e 5×5
- [x] GDD atualizado com essa parte da Gêmea

## Notas

- O Poder Gêmeo dobra a soma dos usos próprios com os de fora.
- O GDD, o GLOSSARY e a frase da demo no CLAUDE.md entram no lote de documentação do fim da etapa.
