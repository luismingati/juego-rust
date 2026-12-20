# 09: Arquétipo de Cura e Escudo

**What to build:** o Escudo e três cartas que transformam cura em Escudo e Escudo em dano.
- **Escudo**: vida extra temporária de uma tropa. Absorve dano antes da vida, depois das reduções de dano (Guarda real, Muralha de escudos), e some no fim da Batalha. A Fortaleza de ferro devolve dano também do que o Escudo absorveu. A tropa que volta pelo Cemitério ou pela Legião volta sem Escudo.
- **O que conta como cura**: a cura do monge (inclusive a Cura em área), a regeneração do Altar, o pulso da Catedral, a cura dos Mártires, a cura do Relicário e o Poder Cura divina.
- Hoje monge, Altar, Catedral e Cura divina pulam as tropas de vida cheia. Com a Égide ativa, essas curas alcançam também tropas de vida cheia, com os feridos sempre na frente. Sem a Égide, nada muda.
- O bloqueio dos Escudeiros, que hoje devolve o dano bloqueado como cura, deixa de contar como cura: não gera Escudo e não é cortado pela Profana.
- **Égide** (Decreto, Incomum): a cura que sobra numa tropa de vida cheia vira Escudo, até metade da vida máxima.
- **Santuário** (Melhoria em Coluna, Incomum): tropas das construções na área causam mais dano enquanto têm Escudo.
- **Retribuição** (Decreto, Raro): quando um Escudo quebra, causa dano em área igual ao que ele absorveu.
- Na Onda Profana, o Escudo gerado também vale metade.
- As três cartas levam a marca de Cura.
- A barra de vida aparece enquanto a tropa tem Escudo, com o Escudo num trecho claro na ponta.

**Blocked by:** 07 (Arquétipo no sorteio)

**Status:** ready-for-agent

- [ ] Escudo na tropa; absorção em função pura testada (reduções primeiro, depois Escudo, depois vida)
- [ ] Conversão da cura excedente em Escudo em função pura testada, com o teto; números no `Balance`
- [ ] Todas as fontes de cura passam pelo mesmo caminho: monge, Cura em área, Altar, Catedral, Mártires, Relicário e Cura divina
- [ ] Com a Égide, as curas alcançam tropas de vida cheia, feridos primeiro; testes no `Sim` com e sem a Égide
- [ ] Bloqueio dos Escudeiros fora do caminho de cura; teste: não gera Escudo e não muda na Profana
- [ ] Bônus de dano do Santuário pelo caminho dos Decretos de dano (a escala de dano das tropas é reescrita a cada passo)
- [ ] Santuário: bônus de dano só enquanto há Escudo
- [ ] Retribuição: dano em área igual ao absorvido, dentro do teto de reações por quadro
- [ ] Testes no `Sim`: com Égide, curar uma tropa de vida cheia cria Escudo e o golpe seguinte não tira vida; o Escudo não passa de metade da vida máxima; o Escudo some no fim da Batalha
- [ ] Testes no `Sim`: cada fonte de cura gera Escudo; na Profana, gera metade; a tropa que volta pelo Cemitério volta sem Escudo
- [ ] Testes no `Sim`: com Santuário, a tropa com Escudo causa mais dano que sem; com Retribuição, o Escudo que quebra fere o inimigo ao lado; a Fortaleza de ferro devolve dano absorvido pelo Escudo (ela já devolve o dano bruto, então deve bastar o teste)
- [ ] Cartas no catálogo com preço, raridade, texto e marca de Cura
- [ ] Barra de vida com o trecho do Escudo; Ficha com os efeitos novos e a origem
- [ ] Demo `shield`; `CLAUDE.md` e GDD (catálogo e Unidades) atualizados
