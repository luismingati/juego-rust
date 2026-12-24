# 04: Marcos na tela e os da Chuva de flechas

**What to build:** nas cópias 5, 10 e 20, um Poder ganha um efeito novo, que soma aos anteriores. O jogador vê na carta quando a compra alcança um marco, vê no painel os três marcos e quais já tem, e a chegada é comemorada. A Chuva de flechas é o primeiro Poder com marcos.

**Blocked by:** 03 (A força acompanha o exército)

**Área de código:** cards, units, ui, debug, documentação

**Status:** done

- [x] Existe um catálogo de marcos por Poder, com o texto de cada um, e uma função pura que diz quais estão alcançados. Um Poder sem marcos prontos não mostra nenhum
- [x] Chuva de flechas com 5 cópias: área 50% maior, também na mira
- [x] Com 10: põe em chamas quem atinge, com as chamas do Incêndio de 1 cópia. Fornalha, Brasa, Estopim e Inferno leem essas chamas como as do Incêndio, e a chuva não conta para o acúmulo do Inferno
- [x] Com 20: uma segunda chuva igual cai 1 s depois no mesmo lugar, sem gastar uso; não cai se a Batalha acabar antes
- [x] Um cenário no `Sim` por marco, com 1 cópia a menos e com a cópia do marco; com Gêmea, o marco chega na metade das compras
- [x] Quando a compra alcança um marco, a carta mostra o texto dele em destaque no lugar da linha de força
- [x] Passar o mouse no Poder do painel mostra os três marcos, com os alcançados acesos. Alcançar um usa a festa do Ápice
- [x] Demo `power-marks`: o painel com os marcos abertos e uma carta prestes a alcançar um, sem nada cobrindo a Mão. Entra no `CLAUDE.md`
- [x] GDD com a tabela de marcos e "marco" no glossário

## Notas da implementação

- **Mapa**: `src/cards/powers.rs` virou a pasta `src/cards/powers/`, com um arquivo por Poder (`arrow_rain`, `war_cry`, `divine_heal`, `wildfire`, `explosion`; o Vendaval continua em `cards/gale.rs`). Em volta deles:
  - `marks.rs`: catálogo (`power_marks`), a função pura `marks_reached(carta, antes, depois)` e a mensagem `MarksReached`, que sai de qualquer compra;
  - `reach.rs`: `PowerSlot::needs_target()` e `PowerSlot::area_radius()`, lidos pela mira, pelo uso e pelo bot;
  - `casting.rs`: `Cast` (cópias, força, alvo, golpe de referência e valores já com força e raio), `CastField` (os parâmetros dos sistemas) e `damage_enemies`, que devolve quem foi atingido e quem morreu;
  - `aftermath.rs`: `PowerAftermath`, que some no fim da Batalha. `Wildfire` e a segunda chuva já o trazem;
  - `drill.rs`: ajudantes de teste (`holding(poder, cópias)`, `use_power`, `sturdy`, `missing_health`).
- `use_powers` só gasta o uso; `release(cast, &mut field)` aplica o efeito e escreve `PowerUsed(Cast)`. Um efeito que sai sem gastar uso pode chamar `release` direto.
- A tela fica em `src/ui/marks_view.rs`: a nota com os três marcos abre ao lado do painel no Planejamento e acima dele na Batalha. A festa usa `celebrate`, a mesma do Ápice, no centro do Tabuleiro.
- **Chamas da Chuva**: o dano sai em golpes de 0,5 s, não a cada passo. O dano contínuo renovava o piscar de golpe e escondia as chamas. O Incêndio ainda bate a cada passo e tem esse efeito.
- **Enquanto a marca durar**, vale ao pé da letra: outra fonte de fogo que renove a marca estende o dano da Chuva, e as chamas sem fim do Inferno o mantêm até a morte. Dentro de um Incêndio, os dois danos se somam.
- **Carta**: o texto do marco toma o lugar do que a compra dá, inclusive do "+1 uso". Se a compra alcança dois marcos, os dois aparecem.
- Conferido em captura: `power-marks` num Tabuleiro 5×5, as duas chuvas e as chamas em campo e, com textos provisórios no Grito, a carta com Selo, dois marcos e Fusão. A nota cobre parte da última coluna do Tabuleiro enquanto aberta; não cobre a Mão nem a prévia.
- A demo `powers` abre no Planejamento e por isso não lança nenhum Poder. Já era assim antes deste ticket.

### Como acrescentar os marcos de um Poder

1. No arquivo do Poder, troque `MARKS` por `Some([texto de 5, de 10, de 20])`. Cada texto tem até 27 letras, para caber numa linha da carta; um teste confere. A carta, o painel e a festa passam a mostrá-los sozinhos.
2. No `cast` do Poder, use `cast.reached(Mark::Fifth)`, `Mark::Tenth` e `Mark::Twentieth`.
3. Se o marco mexe na mira, mude o ramo do Poder em `reach.rs`; o raio já chega pronto em `cast.radius()`.
4. Se o efeito precisa de outro recurso, acrescente-o ao `CastField`. Se precisa de sistema próprio, crie o plugin no arquivo do Poder e registre-o em `powers/mod.rs`.
5. Se algo fica pendente no campo, marque a entidade com `PowerAftermath`.
6. Teste no `Sim` com `holding(poder, cópias)`, com 1 cópia a menos e com a do marco. Acrescente a linha do Poder na tabela de marcos do GDD.
