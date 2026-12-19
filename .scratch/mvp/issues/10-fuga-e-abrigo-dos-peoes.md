# 10: Fuga e abrigo dos peões

Spec: [MVP jogável](../spec.md)

**What to build:** Quando um inimigo chega a ~4 tiles de um peão durante o Cerco, o peão larga o que está fazendo e corre para o castelo, some lá dentro e fica abrigado até a onda inteira morrer; depois reaparece na porta e volta sozinho ao trabalho anterior. Peões longe da onda continuam trabalhando. Peões alcançados no caminho podem morrer.

**Blocked by:** 04, 09

**Status:** done

- [x] Teste de simulação: peão com inimigo a menos de 4 tiles corre ao castelo e some.
- [x] Teste de simulação: o peão abrigado só sai quando a onda inteira morre e retoma a coleta anterior.
- [x] Teste de simulação: peão longe da onda continua coletando.
- [x] No jogo, o peão abrigado desaparece e reaparece na porta do castelo.

**Decisões da implementação** (`src/shelter.rs`):
- Raio de fuga em `Balance::pawn_flee_radius` (4 tiles). O peão guarda a tarefa (coleta com a fonte e o que carregava, obra ou reparo), corre até um tile livre ao lado do castelo e, ao chegar, ganha `Sheltered` + `NoCollision` e fica invisível; abrigados não são alvo de inimigos, torres, golpes em linha, flechas ou Poderes, não entram na seleção nem contam como peão parado, mas continuam na população.
- Durante a fuga e no abrigo o peão ignora ordens do jogador.
- No Cerco, sai quando não há inimigo vivo (fora os que estão recuando) nem grupo pendente; fora do Cerco e da Preparação o abrigo abre na hora. Sai pelo tile livre ao lado do castelo mais perto de onde entrou e retoma a tarefa (carregando, entrega antes; fonte esgotada segue a regra de procurar outra; obra pronta, fica parado).
- Na Preparação ninguém foge. No Sandbox (cenário de testes/debug) os peões fogem se houver inimigo por perto e saem quando não resta inimigo vivo.

