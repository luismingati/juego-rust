# 04: Níveis e Especializações

Spec: [Reino de cartas](../spec.md)

**What to build:** Os níveis das construções.
- Jogar a carta de uma construção em cima da mesma construção sobe o Nível, até 3. Cada nível dá mais tropas e atributos.
- No nível 3 abre uma escolha entre 2 Especializações para cada construção de tropa e para a Torre. Exemplos:
  - Arquearia: fogo (área) ou perfurante (atravessa);
  - Quartel: escudeiros (bloqueiam dano) ou berserkers (dano cresce ao perder vida);
  - Lançaria: alcance longo ou investida;
  - Monastério: cura em área ou bênção de dano;
  - Torre: incendiária ou rápida.
- O Lote mostra o nível.
- Mover construção: no Planejamento, arrastar uma construção para outro Lote custa ouro.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Testes puros: subir nível só com a mesma construção, teto 3, atributos por nível.
- [ ] Teste de simulação: nível 3 abre a escolha, e cada Especialização muda o comportamento em Batalha (um teste por construção).
- [ ] Teste de simulação: mover uma construção cobra ouro e mantém o nível.
