# 08: Duas Investidas simultâneas

**What to build:** quando duas Investidas chegam ao mesmo tempo por entradas diferentes, a Linha de frente se divide em dois grupos, proporcionalmente ao Peso de cada Investida. A Retaguarda acompanha o grupo maior. Quando uma das ameaças acaba, os grupos se juntam de novo numa linha única.

**Blocked by:** 03 (Zona de interceptação e defesa do castelo), 07 (IA inimiga simétrica e contorno pelas pontas)

**Status:** done

- [x] Função pura de divisão proporcional ao Peso, com testes: proporção, arredondamento, pelo menos uma unidade por ameaça quando houver tropas suficientes
- [x] Teste no `Sim`: duas Investidas por entradas diferentes fazem a frente se dividir, com mais Peso no grupo diante da Investida mais pesada
- [x] Teste no `Sim`: a Retaguarda fica com o grupo maior
- [x] Teste no `Sim`: quando uma Investida acaba, os grupos se reúnem numa linha única
- [x] Captura com o Brasão III (segunda entrada desde a rodada 1) mostrando as duas frentes

## Decisões

- A regra pura fica em `src/units/fronts.rs`: `distinct_threats` reconhece as ameaças (inimigos perseguíveis agrupados por proximidade e juntados por faixa de altura, com `formation.lane_gap` = 2 tiles), `share_by_weight` reparte as tropas da Linha de frente pelo Peso de cada ameaça (maiores restos no arredondamento, pelo menos uma por ameaça quando há tropas suficientes, e sem tropas suficientes as ameaças mais pesadas primeiro) e `assign_to_threats` escolhe quem vai para qual ameaça (quem está em contato fica com a ameaça que enfrenta; os livres vão para a ameaça mais próxima que ainda precisa de gente).
- Investidas na mesma faixa de altura (uma atrás da outra pela mesma entrada) contam como uma ameaça só, para que a frente não forme duas linhas uma atrás da outra. Um invasor que passou da Linha de reunião é sempre uma ameaça à parte, mesmo na mesma faixa de uma Investida.
- Com uma ameaça só, a Linha de frente segue exatamente a regra do ticket 03. Com duas ou mais, cada grupo monta a própria linha com as mesmas regras (Zona de interceptação, centro do choque, vagas, reserva e contorno), só diante da sua ameaça. Investidas além da Zona também dividem a frente: cada grupo espera na Linha de reunião na altura da sua Investida.
- Os dois problemas do ticket 03 somem com a divisão: um invasor perto do castelo puxa só a parte proporcional ao Peso dele (em geral uma tropa), e um Corredor que entra e sai do raio do castelo só mexe nessa parte, não na frente livre inteira.
- A Retaguarda acompanha o grupo de maior Peso: o recurso `RearPost` (frente e faixa de altura das vagas desse grupo) é escrito pela IA aliada e lido pelos arqueiros e pelo monge. Fora da faixa, o arqueiro volta para ela atirando; o monge só cura quem está na faixa enquanto a frente está dividida. Com a frente inteira, a faixa não existe e tudo é como antes.
- Os grupos se reúnem sozinhos: quando sobra uma ameaça, a montagem volta a ser a de linha única.
- Demo `fronts`: Brasão III na rodada 1, com uma Investida de 4 e outra de 2 entrando juntas pelas duas entradas abertas.

## Fora do escopo

- As Investidas inimigas não se dividem: cada uma busca a tropa aliada mais próxima, e como as duas primeiras entradas ficam a 6 tiles uma da outra, uma Investida leve tende a escorregar para o grupo aliado maior e as duas ameaças acabam numa faixa só, e então a frente se reúne. A captura mostra a frente dividida antes disso.

