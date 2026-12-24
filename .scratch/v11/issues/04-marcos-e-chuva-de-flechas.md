# 04: Marcos na tela e os da Chuva de flechas

**What to build:** nas cópias 5, 10 e 20, um Poder ganha um efeito novo, que soma aos anteriores. O jogador vê na carta quando a compra alcança um marco, vê no painel os três marcos e quais já tem, e a chegada é comemorada. A Chuva de flechas é o primeiro Poder com marcos.

**Blocked by:** 03 (A força acompanha o exército)

**Área de código:** cards, units, ui, debug, documentação

**Status:** ready-for-agent

- [ ] Existe um catálogo de marcos por Poder, com o texto de cada um, e uma função pura que diz quais estão alcançados. Um Poder sem marcos prontos não mostra nenhum
- [ ] Chuva de flechas com 5 cópias: área 50% maior, também na mira
- [ ] Com 10: põe em chamas quem atinge, com as chamas do Incêndio de 1 cópia. Fornalha, Brasa, Estopim e Inferno leem essas chamas como as do Incêndio, e a chuva não conta para o acúmulo do Inferno
- [ ] Com 20: uma segunda chuva igual cai 1 s depois no mesmo lugar, sem gastar uso; não cai se a Batalha acabar antes
- [ ] Um cenário no `Sim` por marco, com 1 cópia a menos e com a cópia do marco; com Gêmea, o marco chega na metade das compras
- [ ] Quando a compra alcança um marco, a carta mostra o texto dele em destaque no lugar da linha de força
- [ ] Passar o mouse no Poder do painel mostra os três marcos, com os alcançados acesos. Alcançar um usa a festa do Ápice
- [ ] Demo `power-marks`: o painel com os marcos abertos e uma carta prestes a alcançar um, sem nada cobrindo a Mão. Entra no `CLAUDE.md`
- [ ] GDD com a tabela de marcos e "marco" no glossário
