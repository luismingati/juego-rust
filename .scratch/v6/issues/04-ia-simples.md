# 04: IA simples e remoção da IA tática da v4

**What to build:** a Batalha passa a usar uma IA direta para os dois lados, e toda a IA tática da v4 sai do código.
- Cada unidade mira o inimigo mais próximo, anda até ficar no range e bate parada.
- O arqueiro não recua.
- O monge segue e cura o ferido mais próximo; sem ferido, acompanha a Linha de frente aliada mais próxima à distância do seu range; não foge.
- O Corredor corre para o Castelo contornando as tropas.
- O Sitiante e o chefe vão à construção mais próxima.
- As torres mantêm a prioridade (Corredor, Sitiante, mais próximo).
- As unidades se separam sem empurrão, e quem está batendo fica parado.

Ainda não há Formação nem Grito (ticket 05): a luta começa direto.

**Blocked by:** 01 (Grade espacial), 02 (Guarda real e Muralha), 03 (Onda inteira)

**Status:** ready-for-agent

- [ ] Um único sistema de alvo para os dois lados, baseado no inimigo mais próximo via grade espacial; troca de alvo só quando o atual morre ou outro está claramente mais perto
- [ ] Arqueiros sem recuo; monges com as regras acima; Corredor ao Castelo; Sitiante e chefe à construção mais próxima
- [ ] Separação suave sem empurrão por Peso; o Peso sai do código
- [ ] Removidos do código: Zona de interceptação, socorro e recuo da Retaguarda, contorno pelas pontas, divisão de frente, linha inimiga e ritmo do bloco, Linha de reunião e a lentidão em contato
- [ ] Removidos os testes dessas regras e as demos `wall`, `clash` e `fronts`; `CLAUDE.md` atualizado
- [ ] Teste de regressão no `Sim`: lanceiros aliados alcançam e matam arqueiros inimigos que estão atrás de uma frente, sem vai-e-volta
- [ ] Testes no `Sim`: arqueiro alcançado não se afasta; monge cura o ferido mais próximo e não foge; Corredor chega ao Castelo; Sitiante e chefe atacam uma construção; uma Batalha comum termina com vitória de um dos lados
