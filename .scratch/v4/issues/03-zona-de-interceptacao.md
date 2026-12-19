# 03: Zona de interceptação e defesa do castelo

**What to build:** a Linha de frente não sai caçando inimigos pelo mapa. Ela espera na Linha de reunião e avança só até o limite da Zona de interceptação para enfrentar a Investida. Se um inimigo passa desse limite rumo ao castelo, a frente mais próxima recua para defendê-lo. Sem inimigo a interceptar, todos voltam à Linha de reunião em formação.

**Blocked by:** 02 (Formação da Linha de frente)

**Status:** done

- [x] Largura da Zona de interceptação no `Balance` (algo como 6 tiles)
- [x] Teste no `Sim`: um inimigo parado além da Zona de interceptação não atrai a Linha de frente
- [x] Teste no `Sim`: um inimigo dentro da Zona de interceptação é enfrentado pela linha
- [x] Teste no `Sim`: um inimigo que passa da Zona de interceptação rumo ao castelo faz a frente mais próxima recuar para defendê-lo
- [x] Teste no `Sim`: sem inimigos, a tropa volta à Linha de reunião em formação
- [x] Os testes atuais de reagrupamento na Linha de reunião continuam passando ou são atualizados para a nova regra

## Decisões

- A Zona de interceptação vai da Linha de reunião até `formation.interception_width` (6 tiles) à frente dela. A regra pura fica em `src/units/interception.rs` (`Zone`, `Reach`, `most_pressing`) e é aplicada em `line_spot`.
- A ameaça que posiciona a linha é escolhida por faixa: primeiro quem passou da Linha de reunião rumo ao castelo, depois quem está dentro da Zona, por último quem está além dela. Um inimigo além da Zona não puxa a linha para a frente, mas a linha continua acompanhando a altura dele na Linha de reunião.
- Defender o castelo usa a mesma montagem de vagas: a linha se forma entre o invasor e o castelo. Quem já está em contato continua batendo no inimigo em contato, então só a parte livre da frente recua. A divisão real da frente entre duas ameaças fica para o ticket 08.
- Corredores: só contam para a Linha de frente quando voltam a ser alvo normal (`is_chased`, a menos de 8 tiles do castelo). Nesse ponto já passaram da Linha de reunião e entram na faixa de maior prioridade, ou seja, um Corredor que chega ao castelo faz a frente recuar como qualquer invasor. Longe do castelo ele continua ignorado pela formação.
- O choque em andamento continua mandando na posição da linha (`clash_center`), mesmo que o empurrão leve a briga além do limite da Zona.
