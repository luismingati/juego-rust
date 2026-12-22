# 13: Selos com Plantas e Terrenos

**What to build:** os Selos da etapa 1 se combinam com as Plantas e os Terrenos como as regras dizem: a Gêmea multiplica o Pátio, dobra o Traçado régio e traz os Terrenos de duas expansões.

**Blocked by:** 04 (Bosque e Veio de ouro), 05 (Plantas e Terrenos nos cantos do Lote), 08 (Pátio), 11 (Traçado régio)

**Bloqueio externo:** etapa 1, 10 (Gêmea em construções e Melhorias); etapa 1, 11 (Gêmea em Decretos, Poderes, Dádivas e expansão)

**Encaixe:** etapa 1: Selo Gêmea funcionando em construção, Melhoria, Dádiva e "Expandir território"

**Área de código:** board, cards, ui

**Status:** done

- [x] Um Selo na construção ou na Melhoria não muda o desenho de nenhuma Planta
- [x] A Melhoria Gêmea no Pátio conta quatro vezes: as duas contagens se multiplicam; com a Planta no nível 1, conta seis
- [x] A Arena Gêmea no Pátio continua somando cada abate uma vez só
- [x] O Traçado régio aceita os Selos das Dádivas: a Gêmea sobe 2 níveis da Planta escolhida, e a escolha mostra o bônus certo
- [x] "Expandir território" Gêmea revela os Terrenos das duas expansões; com ela selecionada, os quatro aparecem apagados
- [x] Construção Gêmea: o Pasto soma antes de dobrar o Esquadrão, e o Mercado Gêmeo no Veio rende o dobro com o +50%
- [x] A Dourada e a Arrendada não são afetadas pelo Veio: ele só vale em abates e na renda do Mercado
- [x] Cenários no `Sim` para cada combinação acima
- [ ] GDD: as combinações ficam escritas junto dos Selos, das Plantas e dos Terrenos _(documentos: feitos de uma vez no fim da etapa)_
