# 05: Chefes: Conquistador e Guardião

**What to build:** o Chefe deixa de ser sempre o mesmo. Ele é sorteado, anunciado 3 rodadas antes com nome e regra, e tem cor e tamanho próprios. Este ticket cria o conceito e entrega os dois primeiros: O Conquistador (lanceiro que fica furioso com metade da vida) e O Guardião (guerreiro que recebe metade do dano com escolta por perto).

**Blocked by:** 02 (Inimigo separado do sprite), 04 (Revanche do Chefe)

**Status:** ready-for-agent

- [ ] O Chefe é sorteado ao ser anunciado, 3 rodadas antes, e nunca repete o anterior; mesma seed, mesmo Chefe
- [ ] A prévia mostra nome, regra e em que dia ele chega
- [ ] Abaixo de 50% da vida, o Conquistador ganha 50% de cadência e 30% de velocidade; numa revanche abaixo disso, já começa furioso
- [ ] O Guardião recebe metade do dano, inclusive de Poderes, com ao menos 1 inimigo da escolta a até 3 tiles, e dano cheio sem ela
- [ ] Ao cair o Chefe, a escolta foge: não ataca, não paga ouro e não conta como abate
- [ ] Cada Chefe tem nome, tingimento e escala reconhecíveis no meio da luta
- [ ] Números no `Balance`; demo de captura de cada Chefe; GDD atualizado
