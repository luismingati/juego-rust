# 03: Dificuldade e Reinado na faixa da v9

**What to build:** ajustar os números até a v10 inteira ficar tão difícil quanto a v9 e o Reinado ainda acabar um dia.

**Blocked by:** 01 (Linha de base da v10 e origem de cada desvio), 02 (Selos, Pactos e Presságios sem resposta certa)

**Bloqueio externo:** nenhum

**Área de código:** `core` (balance), `cards`, `buildings`, `board`; em último caso, `rounds` (Ondas).

**Status:** ready-for-agent

- [ ] Vitória com 1.000 runs por política, Brasão 0: aleatória 1% a 5%, gulosa 38% a 48%, poupadora 25% a 35%
- [ ] Em cada política, no máximo 10% das runs vencedoras passam do dia 50, e nenhuma chega ao 100
- [ ] Os ajustes seguem a ordem: preço, chance e peso de sorteio do conteúdo novo; números dos efeitos novos; por último as Ondas, começando pelas do Reinado
- [ ] As Ondas só mudam se as notas mostrarem que os dois primeiros passos não bastaram
- [ ] Cartas antigas, Chefes, Traços, Relíquias e Brasões não mudam de número
- [ ] Nenhum ajuste cria teto nas cartas que o ADR 0002 protege. Se o Reinado ficar longo demais, crescem as Ondas dele, não um limite na carta
- [ ] As notas têm uma linha por ajuste: o número antigo, o novo, o desvio do ticket 01 que ele corrige e o efeito medido
- [ ] Se um Selo, Pacto ou Presságio mudar aqui, ou se a vitória da gulosa andar mais de 5 pontos, os afetados são medidos de novo como no ticket 02 e continuam dentro dos 15 pontos
- [ ] Teste que fixava um número copiado do balanceamento passa a ler de lá
- [ ] O GDD mostra os números novos; `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando

## Observações

- Se a medição do ticket 01 e os ajustes do 02 já deixarem tudo na faixa, não invente ajuste: meça uma vez, registre e feche.
- Para tentar um número, use 200 a 400 runs só da política fora da faixa. As 1.000 runs das três políticas ficam para o valor escolhido.
- O relatório oficial do fim sai no ticket 08, depois do que as pessoas acharem.
