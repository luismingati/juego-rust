# 03: Aba Reino com as Casas em cartões grandes

**What to build:** a aba Reino segue a versão C do [protótipo do Conselho](../../prototipos/conselho.html): as quatro Casas em cartões grandes, com as vitórias, o próximo marco e as duas regras lado a lado; embaixo, Brasão e Relíquias. Um resumo da run fica ao lado de "Começar" em todas as abas. Com isso o jogador vê a Maestria e escolhe a regra.

**Blocked by:** 01: A run guarda Casa, regra e Provação

**Bloqueio externo:** nenhum

**Área de código:** meta (telas do Conselho), debug (demos)

**Status:** ready-for-agent

- [ ] Cada cartão mostra arte, nome, contagem de vitórias (três marcas até a 3ª), o próximo marco e as regras original e alternativa, uma ao lado da outra
- [ ] Sem vitória com a Casa, a alternativa aparece apagada, com "Abre na 1ª vitória com ela"; antes da 3ª, o marco cita o nome da carta exclusiva
- [ ] A Casa bloqueada mostra só como liberá-la, como hoje
- [ ] Clicar numa regra escolhe a Casa e a regra; a escolhida fica destacada
- [ ] A construção mostrada na Casa é a da regra escolhida (Torre, na alternativa do Arco)
- [ ] Brasão e Relíquias ficam embaixo, com tudo o que mostram hoje: as regras de cada Brasão, os Espaços e como abri-los, e o texto da Relíquia ao passar o mouse
- [ ] O resumo "Casa (alternativa) · Brasão · Provação · N de M Relíquias" fica ao lado de "Começar", nas duas abas de hoje e nas que vierem, e muda na hora
- [ ] Cabe em 1280×720 no caso mais cheio: quatro Casas com as duas regras, Brasão V, 3 Espaços e todas as Relíquias
- [ ] A primeira run, com Perfil vazio, mostra só a Casa do Ferro liberada e não corta nada
- [ ] Teste no `Sim`: vencer uma run e voltar ao Conselho libera a alternativa daquela Casa e só dela
- [ ] Demo nova `council-kingdom`, com o caso mais cheio; `council` continua abrindo na aba Reino, com o layout novo
- [ ] GDD ("Entre runs" e "Interface"), glossário (Maestria e Conselho) e a lista de demos do `CLAUDE.md` atualizados
