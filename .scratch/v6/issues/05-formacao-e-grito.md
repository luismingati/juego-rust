# 05: Formação e Grito

**What to build:** a Batalha começa pela Formação.
- A Onda vem pela direita e as tropas saem da esquerda. Os dois exércitos se posicionam frente a frente dos lados da Linha central, com 3 tiles entre as Linhas de frente.
- Cada tipo forma colunas verticais centralizadas: guerreiros, lanceiros, arqueiros, monges, com a profundidade da Retaguarda proporcional ao range. Quando a coluna enche, abre outra atrás; o bloco cresce para trás e para os lados, nunca para a frente.
- Os Corredores inimigos ficam nas pontas, e o chefe no centro da primeira coluna.
- Ninguém ataca durante a Formação, nem as torres.
- O Grito ("Ao ataque!" na tela, com leve tremor de câmera) vem quando todos estão formados, ou no máximo 8 s depois do início. Então a IA do ticket 04 assume. Quem não chegou entra na luta de onde estiver, e quem nasce durante a Batalha entra direto na luta.
- A Formação obedece à velocidade da Batalha (os 8 s são tempo de jogo), e a velocidade escolhida se mantém de uma rodada para a outra, para a Formação não virar tempo morto em 4×.

**Blocked by:** 04 (IA simples)

**Status:** ready-for-agent

- [ ] Linha central e tempo máximo da Formação no `Balance`
- [ ] Posições da Formação em função pura testada: ordem por tipo, profundidade por range, colunas centralizadas, nova coluna atrás quando enche, Corredores nas pontas, chefe no centro, espelhada para o lado inimigo
- [ ] Regra do Grito em função pura testada (todos formados ou tempo máximo)
- [ ] Testes no `Sim`: os dois lados formam com 3 tiles (± tolerância) entre as frentes e a Retaguarda atrás; com o dobro de unidades a frente fica no mesmo lugar; ninguém (unidades e torres) causa dano antes do Grito; Grito aos 8 s com um retardatário; tropa criada durante a luta entra direto em combate
- [ ] Testes no `Sim`: em 4×, a Formação termina em um quarto do tempo real; a velocidade escolhida numa Batalha continua na seguinte
- [ ] Texto "Ao ataque!" e tremor no Grito (view)
- [ ] Demo `charge`: os dois exércitos formados um instante antes do Grito; `CLAUDE.md` atualizado
