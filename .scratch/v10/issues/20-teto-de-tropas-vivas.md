# Teto de tropas vivas

Type: grilling
Status: resolved
Blocked by: 04, 05, 06, 09, 12, 13

## Question

O teto de 80 tropas vivas aguenta o que a v10 soma, ou precisa mudar?

- Quem passa a disputar o limite: Gêmea, Celeiro, Vira-casaca, Pasto, Primogênitos, Segunda vida, Guarnição, a Vidente, o Desertor, além de Alojamento, Soldo e Cidadela.
- Em que dia uma run boa bate no teto, e quanto do que o jogador comprou se perde aí.
- O que fazer com a tropa que não cabe: nada, ou virar força nas que estão em campo, como a "Força extra" dos inimigos acima de 250.
- Quem fica de fora quando o teto corta, e como a tela avisa.
- O custo em FPS de um teto maior, com a demo `horde` como referência.

## Answer

As regras estão em "Teto de tropas vivas", na [seção 12 do GDD](../../../docs/GDD.md). Luis aceitou as cinco recomendações:

1. **250 tropas**, igual ao dos inimigos.
2. **A sobra vira Força extra** de vida, dano e cura.
3. **Corte proporcional**, com pelo menos 1 tropa por Esquadrão. Hoje o teto enche na ordem dos Lotes (`src/board/squads.rs`) e os últimos Esquadrões somem sem aviso.
4. **Quem volta** ocupa o próprio lugar; **convertidos** têm 50 vagas à parte. Muda a regra decidida em [Os seis Decretos novos](04-os-seis-decretos-novos.md).
5. **Aviso** só acima do teto, perto do "Batalhar" e na Ficha.

Efeitos contados por tropa seguem as que estão em campo. Isso é consequência das regras acima e não foi perguntado à parte.

### Medição

Tropas que o Tabuleiro geraria sem teto, no jogo da v9, Brasão 0, 25 runs da gulosa e 40 da poupadora:

| Dia | Gulosa (mediana) | Poupadora (mediana) | Runs acima de 80 |
|---|---|---|---|
| 15 | 36 | 44 | 0 de 21 |
| 20 | 47 | 72 | 2 de 18 |
| 25 | 70 | 103 | 9 de 16 |
| 30 | 97 | 153 | 9 de 11 |
| 35 | 264 | 353 | 6 de 6 |

- Do dia 35 em diante, de 6 a 9 Esquadrões em média não entravam em campo.
- A gulosa foi interrompida pelo tempo da medição, o que pode deixar de fora runs longas. Há poucas amostras do dia 30 em diante.
- FPS: o registro da v8 tem 500 tropas contra 250 inimigos a 50–60 fps em release. Este ambiente não tem placa de vídeo, então nada foi medido de novo.
