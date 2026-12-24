# 02: Cópias dão usos até a 5ª e força depois

**What to build:** repetir um Poder dá mais um uso até a 5ª cópia e, da 6ª em diante, 20% de força por cópia, sem limite. A carta na Mão diz quantas cópias o jogador tem e o que a próxima dá; o painel de Poderes mostra as cópias e a força atual.

**Blocked by:** 01 (Bot guarda a Cura e base de medição)

**Área de código:** cards, ui, bot, documentação

**Status:** ready-for-agent

- [ ] O espaço de Poder guarda as cópias, e os usos e a força saem delas por funções puras: 5 cópias dão 5 usos e ×1; 6 dão 5 usos e ×1,2; 10 dão ×2; 20 dão ×4
- [ ] A força multiplica o dano da Chuva de flechas, do Incêndio e da Explosão, a cura da Cura divina e o bônus de dano do Grito de guerra. A velocidade do Grito fica em +30%
- [ ] Gêmea conta cada cópia em dobro e não passa de 5 usos por conta própria, também quando o Selo chega a um Poder que já estava no espaço
- [ ] Relicário, Desertor e Tempestade mexem nos usos depois do limite de 5, com um cenário no `Sim` para cada um. O Relicário não conta como cópia
- [ ] Descartar um Poder perde as cópias; os Tambores de guerra continuam iguais
- [ ] A carta mostra "Você tem N" e o que a compra dá (+1 uso ou +20% de força), somando o efeito da Gêmea; o texto cabe na carta
- [ ] O painel mostra cópias e força sem cobrir a Mão nem a prévia, conferido em captura
- [ ] O relatório do bot passa a contar cópias de verdade
- [ ] GDD e glossário trazem a regra das cópias

## Notas para quem implementa

- O espaço guarda hoje só os usos por Batalha, já com a Gêmea e o Relicário somados. Separar as três coisas é a primeira parte do trabalho.
