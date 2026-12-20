# 10: Arquétipo de Ouro

**What to build:** três cartas que transformam ouro guardado em força na Batalha.
- O ouro guardado é medido uma vez, no começo da Batalha, e nada é gasto.
- **Mercenários** (Decreto, Incomum): +1% de dano das tropas a cada 10 de ouro guardado, com teto.
- **Cofre-forte** (Melhoria em Cruz, Incomum): para as construções na área, o ouro guardado conta em dobro em Mercenários e Soldo.
- **Soldo** (Decreto, Raro): +1 tropa por Esquadrão a cada 50 de ouro guardado, com teto e dentro do teto de tropas vivas.
- As três cartas levam a marca de Ouro.
- A Ficha da construção mostra o bônus de dano e de tropas que ela recebe do ouro guardado agora, com a origem.

**Blocked by:** 03 (Juros com teto crescente), 07 (Arquétipo no sorteio)

**Status:** ready-for-agent

- [ ] Bônus de dano e de tropas por ouro guardado em funções puras testadas, com teto e com o dobro do Cofre-forte; números no `Balance`
- [ ] Medição do ouro guardado no começo da Batalha
- [ ] Bônus de dano dos Mercenários pelo caminho dos Decretos de dano (a escala de dano das tropas é reescrita a cada passo)
- [ ] Soldo somado ao Esquadrão junto de Recrutamento, Alojamento e Aprimoramentos, respeitando o teto de tropas vivas
- [ ] Testes no `Sim`: com Mercenários, as tropas causam mais dano com ouro guardado do que sem; o bônus para no teto; ouro ganho durante a Batalha não muda o bônus
- [ ] Testes no `Sim`: com Soldo, o Esquadrão sai maior com ouro guardado; com Cofre-forte, só as construções na Cruz recebem o dobro
- [ ] Teste no `Sim`: com o Tesouro do Rei, os Juros sem teto fazem o bônus crescer de uma rodada para a outra
- [ ] Cartas no catálogo com preço, raridade, texto e marca de Ouro
- [ ] Ficha recebe o ouro guardado (hoje só recebe Tabuleiro, Decretos e `Balance`) e mostra os efeitos novos com a origem, atualizada quando o ouro muda no Planejamento
- [ ] Total de tropas da Ficha igual ao Esquadrão que sai de fato (hoje não soma Casa nem Relíquia); teste
- [ ] GDD (catálogo) atualizado
