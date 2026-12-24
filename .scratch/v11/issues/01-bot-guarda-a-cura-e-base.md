# 01: Bot guarda a Cura e base de medição

**What to build:** o bot deixa de gastar a Cura divina no Grito, quando ninguém está ferido, e passa a usá-la quando metade das tropas estiver ferida. O relatório mostra as cópias de cada Poder no fim da run. Com isso, fica guardada a base de medição do jogo antes de qualquer mudança nos Poderes.

**Blocked by:** None (can start immediately)

**Área de código:** bot, documentação

**Status:** done

- [x] A Cura divina só sai quando pelo menos metade das tropas vivas está ferida, mirando onde os feridos estão; os outros Poderes continuam saindo no Grito
- [x] A regra de quando curar é uma função pura com testes; um cenário no `Sim` mostra que a Cura não sai no Grito e sai depois
- [x] O relatório mostra as cópias por Poder no fim da run (média e maior). Enquanto cópias e usos forem a mesma coisa, conta os usos comprados
- [x] A mesma seed com a mesma política continua dando a mesma run
- [x] Base com 1.000 runs por política em `.scratch/v11/baseline.txt`, com as mesmas seeds da v10
- [x] O `CLAUDE.md` descreve o novo comportamento do bot e a base da v11

## Notas da implementação

- A regra está em `heal_target` (`src/bot/powers.rs`): com metade ou mais das tropas vivas feridas, a Cura mira o ferido cuja área alcança mais feridos. Qualquer vida perdida conta como ferida. Sai um uso por passo, e a regra é conferida de novo antes do seguinte.
- As cópias saem de `uses_per_round` no fim da run. Com a Gêmea, contam em dobro; Poder descartado não conta. A média é só das runs que terminaram com o Poder.
- Base: Brasão 0, seeds 1 a 1000, como na v10.

| Política | Fim da v10 | Base da v11 | Passam da rodada 50, das que venceram |
|---|---|---|---|
| Aleatória | 4,8% | 4,9% | 0% |
| Gulosa | 42,6% | 43,0% | 2,8% |
| Poupadora | 25,2% | 26,0% | 6,9% |

- As políticas compram muitas cópias no fim do Reinado: a maior contagem foi de 1.396 na Chuva de flechas, pela gulosa. Com a força sem teto da v11, essas runs merecem atenção na medição.
