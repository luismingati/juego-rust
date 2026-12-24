# 08: Marcos da Explosão

**What to build:** a Explosão atordoa com 5 cópias, dobra o raio com 10 e detona em cadeia com 20.

**Blocked by:** 04 (Marcos na tela e os da Chuva de flechas)

**Área de código:** cards, units, ui, documentação

**Status:** ready-for-agent

- [ ] Com 5 cópias, atordoa por 1,5 s quem sobrevive; o Chefe continua imune
- [ ] Com 10, o raio dobra, também na mira
- [ ] Com 20, quem morre na Explosão explode com metade do dano dela e pode continuar a cadeia, pela fila de reações e dentro do teto dela por quadro. Cada explosão da cadeia causa esse mesmo dano, sem cortar pela metade de novo
- [ ] A cadeia conta para a Façanha Maior cadeia como a da Morte explosiva
- [ ] Um cenário no `Sim` por marco, com 1 cópia a menos e com a cópia do marco, e um que mostra a cadeia respeitando o teto por quadro
- [ ] Os marcos aparecem na carta e no painel; GDD atualizado
