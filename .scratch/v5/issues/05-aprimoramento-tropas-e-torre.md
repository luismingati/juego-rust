# 05: Aprimoramento das construções de tropa e da Torre

**What to build:** quando Quartel, Lançaria, Arquearia, Monastério ou Torre chegam ao nível 2, o jogo sorteia 2 entre os 3 Aprimoramentos daquela construção e abre a tela de escolha. Enquanto a escolha estiver pendente, a Batalha fica bloqueada. O par sorteado fica guardado na construção e não muda se a tela fechar ou se o Tabuleiro mudar. O bônus escolhido aparece no Esquadrão ou na Torre a partir da Batalha seguinte, e também na Ficha.

Conjuntos (tabela do GDD):
- Quartel: +1 tropa · +20% vida · +Peso
- Lançaria: +1 tropa · +20% dano · +15% alcance
- Arquearia: +1 tropa · +20% cadência · +20% alcance
- Monastério: +1 monge · +25% cura · +20% alcance
- Torre: +20% dano · +20% cadência · +20% alcance

**Blocked by:** 02 (Tela de escolha genérica), 04 (Ficha de Construção)

**Status:** ready-for-agent

- [ ] Conjuntos de Aprimoramento por construção e valores no `Balance`
- [ ] Sorteio de 2 distintos do conjunto da construção, com o gerador da run, ao chegar ao nível 2; função pura testada
- [ ] Construção de nível 2 ou mais sem Aprimoramento fica pendente e bloqueia a Batalha; se houver também Especialização pendente, o Aprimoramento vem antes
- [ ] Escolha por mensagem, como a de Especialização; a tela genérica mostra as 2 opções
- [ ] Teste no `Sim`: chegar ao nível 2 deixa a escolha pendente, a Batalha fica bloqueada, e escolher libera a Batalha e aplica o bônus ao Esquadrão
- [ ] Teste no `Sim`: o par sorteado não muda entre quadros nem com mudanças no Tabuleiro
- [ ] Bônus aplicado nos mesmos cálculos de atributo do Esquadrão e da Torre
- [ ] A Ficha mostra o Aprimoramento e o soma na linha do atributo
- [ ] Demo `refine` (tela de Aprimoramento aberta)
