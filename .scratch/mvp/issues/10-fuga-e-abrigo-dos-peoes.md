# 10: Fuga e abrigo dos peões

Spec: [MVP jogável](../spec.md)

**What to build:** Quando um inimigo chega a ~4 tiles de um peão durante o Cerco, o peão larga o que está fazendo e corre para o castelo, some lá dentro e fica abrigado até a onda inteira morrer; depois reaparece na porta e volta sozinho ao trabalho anterior. Peões longe da onda continuam trabalhando. Peões alcançados no caminho podem morrer.

**Blocked by:** 04, 09

**Status:** ready-for-agent

- [ ] Teste de simulação: peão com inimigo a menos de 4 tiles corre ao castelo e some.
- [ ] Teste de simulação: o peão abrigado só sai quando a onda inteira morre e retoma a coleta anterior.
- [ ] Teste de simulação: peão longe da onda continua coletando.
- [ ] No jogo, o peão abrigado desaparece e reaparece na porta do castelo.
