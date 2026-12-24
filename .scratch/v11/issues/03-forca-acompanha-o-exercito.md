# 03: A força acompanha o exército

**What to build:** Chuva de flechas, Incêndio e Explosão batem conforme o Esquadrão ou a Torre mais forte do Tabuleiro, nunca menos que hoje. A Cura divina recupera metade da vida máxima de cada tropa.

**Blocked by:** 02 (Cópias dão usos até a 5ª e força depois)

**Área de código:** cards, units, ui, documentação

**Status:** done

- [x] O golpe de referência é o maior dano entre Esquadrões e Torres do Tabuleiro, medido no Grito, com nível de luta, bônus somados, multiplicadores e Força extra
- [x] Fúria, Pacto de sangue, Santuário e o Grito de guerra não entram no golpe de referência, e ele não muda se o Esquadrão cair
- [x] Múltiplos com 1 cópia: Chuva de flechas 3,3×, Explosão 12,5×, Incêndio 1,25× por segundo. O dano nunca fica abaixo de 40, 150 e 15 por segundo, também sem construção que ataque
- [x] A Cura divina recupera 50% da vida máxima da tropa, vezes a força das cópias
- [x] No `Sim`: com um Quartel de nível 1, a Chuva, a Explosão e o Incêndio causam o mesmo de hoje; o dano cresce com o nível da construção mais forte; só com Torres, a Torre vale de referência
- [x] No sandbox e usado antes do Grito, o Poder usa o golpe do Tabuleiro naquele momento
- [x] Peso do ouro limita o dano; a Onda Profana corta a cura pela metade; Jejum e Exaustão param a cura
- [x] A carta e o painel explicam a força nova: o múltiplo na carta e o dano atual no painel
- [x] GDD com a tabela nova dos Poderes

## Notas para quem implementa

- Com o piso, 3,3 × 12 dá 39,6, e o valor que vale é 40.
- O Decreto Mesma lâmina já procura o Esquadrão mais forte no Grito, mas não olha Torres nem todos os multiplicadores. Vale partir dele.

## Notas da implementação

- **Golpe de referência**: `src/board/reference_blow.rs`. `strongest_blow` é a conta pura, com as mesmas contas de `fighting_figures` (`squad_figures` e `tower_shot`). O `SystemParam` `ReferenceBlow::damage()` dá o valor medido no Grito ou, sem ele, o do Tabuleiro na hora. A medida sai depois da Moenda e se apaga ao entrar e ao sair da Batalha.
- **Força dos Poderes**: `src/cards/power_force.rs`. `power_values(carta, golpe, força, balance)` traz o dano com o mínimo e a força das cópias; `healed_by_power` faz o mesmo com a Cura. O Vendaval do ticket 09 pode pedir `power_values(ArrowRain, golpe, força do Vendaval, …)`, e a chama de 1 cópia do 04 é `power_values(Wildfire, golpe, 1.0, …)`.
- Os múltiplos ficam em `balance.cards.powers` (`PowerBalance`); os mínimos continuam no catálogo.
- `use_powers` já tem 11 parâmetros. Se um marco pedir mais, agrupe em um `SystemParam`.
- **Fora do golpe**: além de Fúria, Pacto de sangue, Santuário e Mercenários, também Crônica de guerra, Espólio das ruínas, Mesma lâmina e o bônus da Tempestade, porque o número de dano da Ficha não os inclui.
- **O mínimo não está na carta**, só no GDD: com ele o texto passava para 4 linhas e o desenho sumia nas cartas com Selo e compra. A carta diz "3,3× seu golpe mais forte numa área".
- **Painel**: espaços de 104 px, com "Dano 1,16 mi", "Dano 1.263/s" ou "Cura 1.080%", já com as cópias. Com o mouse num Poder com Selo, a regra do Selo ocupa o lugar. `compact`, em `core/text.rs`, abrevia os números.
- Conferido em captura com uma demo temporária, não guardada: 108 cópias, Arquearia de nível 22 e de nível 30, no Planejamento e na Batalha.
- **Bot**, 100 runs por política, seeds 1 a 100, contra o merge do ticket 01 (`344726a`). Nenhum número foi ajustado:

| Política | Vitórias, ticket 01 | Vitórias, agora | Além da rodada 50, antes | Agora |
|---|---|---|---|---|
| Aleatória | 5 | 5 | 0 | 0 |
| Gulosa | 44 | 45 | 0 | 0 |
| Poupadora | 26 | 27 | 1 (3,8%) | 2 (7,4%) |
