# 03: A força acompanha o exército

**What to build:** Chuva de flechas, Incêndio e Explosão batem conforme o Esquadrão ou a Torre mais forte do Tabuleiro, nunca menos que hoje. A Cura divina recupera metade da vida máxima de cada tropa.

**Blocked by:** 02 (Cópias dão usos até a 5ª e força depois)

**Área de código:** cards, units, ui, documentação

**Status:** ready-for-agent

- [ ] O golpe de referência é o maior dano entre Esquadrões e Torres do Tabuleiro, medido no Grito, com nível de luta, bônus somados, multiplicadores e Força extra
- [ ] Fúria, Pacto de sangue, Santuário e o Grito de guerra não entram no golpe de referência, e ele não muda se o Esquadrão cair
- [ ] Múltiplos com 1 cópia: Chuva de flechas 3,3×, Explosão 12,5×, Incêndio 1,25× por segundo. O dano nunca fica abaixo de 40, 150 e 15 por segundo, também sem construção que ataque
- [ ] A Cura divina recupera 50% da vida máxima da tropa, vezes a força das cópias
- [ ] No `Sim`: com um Quartel de nível 1, a Chuva, a Explosão e o Incêndio causam o mesmo de hoje; o dano cresce com o nível da construção mais forte; só com Torres, a Torre vale de referência
- [ ] No sandbox e usado antes do Grito, o Poder usa o golpe do Tabuleiro naquele momento
- [ ] Peso do ouro limita o dano; a Onda Profana corta a cura pela metade; Jejum e Exaustão param a cura
- [ ] A carta e o painel explicam a força nova: o múltiplo na carta e o dano atual no painel
- [ ] GDD com a tabela nova dos Poderes

## Notas para quem implementa

- Com o piso, 3,3 × 12 dá 39,6, e o valor que vale é 40.
- O Decreto Mesma lâmina já procura o Esquadrão mais forte no Grito, mas não olha Torres nem todos os multiplicadores. Vale partir dele.
