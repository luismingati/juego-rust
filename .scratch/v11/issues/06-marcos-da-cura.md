# 06: Marcos da Cura divina

**What to build:** a Cura divina deixa Escudo com 5 cópias, alcança o campo inteiro com 10 e traz de volta quem caiu com 20.

**Blocked by:** 04 (Marcos na tela e os da Chuva de flechas)

**Área de código:** cards, units, ui, bot, documentação

**Status:** ready-for-agent

- [ ] Com 5 cópias, a cura que sobra vira Escudo mesmo sem a Égide, até metade da vida máxima, somado ao limite de cada Égide. Também vale para tropas com a vida cheia
- [ ] Com 10, cura todas as tropas do campo e não pede alvo, no jogo e no bot
- [ ] Com 20, as tropas que caíram na Batalha voltam no lugar em que caíram, com metade da vida
- [ ] Cada tropa volta no máximo uma vez por Batalha por este marco e dentro do teto de tropas; soma com Cemitério, Legião dos Mártires e Segunda vida
- [ ] Com Jejum ou Exaustão, ninguém volta. Na Onda Profana, a cura e o Escudo valem metade
- [ ] Um cenário no `Sim` por marco, com 1 cópia a menos e com a cópia do marco, e um para a segunda Cura, que não traz a mesma tropa de novo
- [ ] Os marcos aparecem na carta e no painel; GDD atualizado

## Notas para quem implementa

- Como a Cura de 20 cópias já alcança o campo todo, "quem caiu na área" quer dizer todos os que caíram.
