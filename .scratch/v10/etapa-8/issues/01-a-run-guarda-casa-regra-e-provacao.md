# 01: A run guarda Casa, regra e Provação

**What to build:** prefactor da etapa. A configuração da run deixa de guardar só a Casa e passa a guardar Casa, regra (original ou alternativa) e Provação (nenhuma ou uma das seis). O Perfil passa a contar as vitórias por Casa e o maior Brasão vencido em cada Provação. Nenhuma regra alternativa nem Provação tem efeito ainda, e a tela não muda: o que se verifica é a escolha, a validação e a gravação, no `Sim`.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** meta, board (Esquadrão e construção inicial), economy (Juros)

**Status:** ready-for-agent

- [ ] Os pontos que hoje consultam a Casa (atributos das tropas, construção inicial, teto de Juros, recuperação do castelo e texto da regra) perguntam pela regra em vigor; com a regra original, o jogo fica igual ao de hoje
- [ ] Existe uma ordem do Conselho para escolher a regra e outra para escolher a Provação, ignoradas fora do Conselho
- [ ] A regra alternativa só é aceita com pelo menos 1 vitória com aquela Casa; a Provação, só com pelo menos 1 Vitória no Perfil
- [ ] Escolher outra Casa volta a regra para a original
- [ ] Ao abrir o Conselho, a Provação volta para "Nenhuma" e a regra para a original, também em "Jogar de novo"; a Casa e o Brasão continuam lembrados como hoje
- [ ] A regra e a Provação escolhidas não são gravadas no Perfil
- [ ] A queda do primeiro Chefe soma 1 vitória só para a Casa jogada, em qualquer Brasão, e grava a marca da Provação com o maior Brasão, no mesmo ponto em que a Vitória já é gravada
- [ ] Perder ou encerrar o Reinado depois não apaga nada, e os Chefes seguintes não somam de novo
- [ ] As chaves novas do Perfil são lidas e escritas; a ausente vale zero (ou "sem marca"), a desconhecida é ignorada e a versão do Perfil não muda
- [ ] Um Perfil antigo com vitórias abre sem perder nada e começa a contagem das Casas em zero
- [ ] Funções puras com testes: marcos da Maestria (1ª e 3ª vitória), próximo marco, marca que só sobe, título com as seis marcas
- [ ] Os nomes e as regras das seis Provações e das quatro regras alternativas ficam num catálogo só, com os números lidos do `Balance`
- [ ] GDD: Perfil, em "Entre runs", descreve as contagens novas. A Maestria e a Provação saem de "Planejado" no glossário só nos tickets que as põem em jogo
