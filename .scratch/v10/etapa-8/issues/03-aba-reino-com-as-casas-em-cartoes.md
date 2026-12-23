# 03: Aba Reino com as Casas em cartões grandes

**What to build:** a aba Reino segue a versão C do [protótipo do Conselho](../../prototipos/conselho.html): as quatro Casas em cartões grandes, com as vitórias, o próximo marco e as duas regras lado a lado; embaixo, Brasão e Relíquias. Um resumo da run fica ao lado de "Começar" em todas as abas. Com isso o jogador vê a Maestria e escolhe a regra.

**Blocked by:** 01: A run guarda Casa, regra e Provação

**Bloqueio externo:** nenhum

**Área de código:** meta (telas do Conselho), debug (demos)

**Status:** done

- [x] Cada cartão mostra arte, nome, contagem de vitórias (três marcas até a 3ª), o próximo marco e as regras original e alternativa, uma ao lado da outra
- [x] Sem vitória com a Casa, a alternativa aparece apagada, com "Abre na 1ª vitória com ela"; antes da 3ª, o marco cita o nome da carta exclusiva
- [x] A Casa bloqueada mostra só como liberá-la, como hoje
- [x] Clicar numa regra escolhe a Casa e a regra; a escolhida fica destacada
- [x] A construção mostrada na Casa é a da regra escolhida (Torre, na alternativa do Arco)
- [x] Brasão e Relíquias ficam embaixo, com tudo o que mostram hoje: as regras de cada Brasão, os Espaços e como abri-los, e o texto da Relíquia ao passar o mouse
- [x] O resumo "Casa (alternativa) · Brasão · Provação · N de M Relíquias" fica ao lado de "Começar", nas duas abas de hoje e nas que vierem, e muda na hora
- [x] Cabe em 1280×720 no caso mais cheio: quatro Casas com as duas regras, Brasão V, 3 Espaços e todas as Relíquias
- [x] A primeira run, com Perfil vazio, mostra só a Casa do Ferro liberada e não corta nada
- [x] Teste no `Sim`: vencer uma run e voltar ao Conselho libera a alternativa daquela Casa e só dela
- [x] Demo nova `council-kingdom`, com o caso mais cheio; `council` continua abrindo na aba Reino, com o layout novo
- [x] GDD ("Entre runs" e "Interface"), glossário (Maestria e Conselho) e a lista de demos do `CLAUDE.md` atualizados

## Notas

- As Casas saíram da moldura com fita: cada uma é um cartão. As duas regras são os botões; a arte e o nome não são clicáveis.
- O texto da Relíquia aparece embaixo da coleção: a apontada, senão a que ficou de fora com o motivo, senão a última equipada.
- A frase "Prepare o reino antes da próxima defesa" saiu para caber em 1280×720.

- O texto do `CLAUDE.md` está em `.scratch/v10/demos/`; o coordenador da v10 junta tudo no fim.
