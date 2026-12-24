# 07: Marcos do Incêndio

**What to build:** o Incêndio dura o dobro com 5 cópias, se espalha quando alguém morre nele com 10 e fere o Chefe em dobro com 20.

**Blocked by:** 04 (Marcos na tela e os da Chuva de flechas)

**Área de código:** cards, units, documentação

**Status:** done

- [x] Com 5 cópias dura 10 s
- [x] Com 10, o inimigo que morre no fogo do Incêndio espalha as chamas por 3 s aos inimigos ao redor, pela fila de reações e dentro do teto dela por quadro
- [x] Com 20, causa o dobro de dano no Chefe, ainda sujeito ao Peso do ouro
- [x] Fornalha, Brasa, Estopim e Inferno continuam lendo as chamas como hoje
- [x] Um cenário no `Sim` por marco, com 1 cópia a menos e com a cópia do marco
- [x] Os marcos aparecem na carta e no painel; GDD atualizado

## Notas da implementação

- **Golpes de 0,5 s**: o Incêndio batia a cada passo e renovava o piscar de golpe, que escondia as chamas. Agora fere a cada 0,5 s (`FireClock`, o mesmo relógio das chamas da Chuva). O dano total não muda: 75 com 1 cópia. O primeiro golpe sai em até 0,5 s; a marca de chamas continua imediata.
- **Peso do ouro**: antes o limite valia para cada passo (1/64 s) e quase nunca pegava. Agora um Incêndio causa no máximo 2× o ouro guardado por segundo em cada inimigo, no mínimo 20. Com 1 cópia e sem exército (7,5 por golpe) nada muda; ele passa a cortar quando metade do dano por segundo supera o ouro. O dobro no Chefe entra antes do limite. A medição do ticket 10 deve levar isso em conta.
- **Outros efeitos do golpe maior**: a Façanha Maior golpe pode vir do Incêndio, e o excesso que o Golpe de misericórdia aproveita cresce.
- **"Morre no fogo"** é morrer dentro da área, por qualquer golpe. Só o Incêndio lançado se espalha.
- **Fogo espalhado**: `DeathTrigger::SpreadFire` passa pela fila de reações, e `settle_spread_fires` acende o fogo. Regras da spec: 3 s, metade do raio, mesmo dano por segundo, sem se espalhar de novo. O fator do Chefe também passa.
- **Mesmo lugar**: quem morre a menos de meio raio de um fogo espalhado só renova o tempo dele, como no Chão em chamas. Isso segura o número de fogos numa horda.
- **Sem somar**: em cada golpe, o inimigo sofre só o mais forte dos fogos espalhados em volta, além dos Incêndios lançados.
- **Maior cadeia**: os abates do fogo espalhado entram na cadeia da morte que o criou.
- O texto da carta segue com "Fogo por 5 s", o efeito de 1 cópia; o marco aparece na linha dele e no painel.
- Conferido em captura, com cenas provisórias: as chamas à vista entre os golpes, o fogo espalhado queimando quem está fora da área, a nota do painel e a carta prestes a alcançar o marco de 20.
