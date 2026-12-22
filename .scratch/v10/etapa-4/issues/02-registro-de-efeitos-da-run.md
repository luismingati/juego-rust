# 02: Registro de efeitos da run

**What to build:** prefactor. Um lugar único guarda os efeitos ganhos durante a run, para sempre, por um número de rodadas ou até o próximo uso. Cada sistema o consulta pelo mesmo caminho em que já consulta as Relíquias. O primeiro efeito ligado prova o caminho inteiro: trocar a Mão custa o dobro por 3 rodadas.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** rounds, cards (troca de Mão), meta (caminho das Relíquias)

**Status:** ready-for-agent

- [ ] O registro aceita efeitos permanentes, com prazo em rodadas e "até o próximo uso", e diz o que está valendo e quanto falta
- [ ] O prazo conta a rodada em que o efeito começou: "por 3 rodadas", aceito no dia 3, vale nos dias 3, 4 e 5, e já não vale no 6
- [ ] O prazo segue a rodada de verdade, não a posição no calendário dos inimigos
- [ ] O registro zera ao começar uma run nova e ao voltar ao Conselho
- [ ] O preço da troca de Mão passa pelo registro em todos os lugares que o mostram ou cobram (regra, botão e bot); a troca grátis do Mapa do Batedor continua grátis, e o dobro soma com o do Brasão por multiplicação
- [ ] Cenário no `Sim`: com o efeito posto direto no registro, a troca custa o dobro por 3 rodadas e volta ao preço normal na 4ª
- [ ] Funções puras com testes: prazos, uso único e efeitos iguais somados
- [ ] Só entra no registro o que já tem um sistema que o consulta; os outros efeitos chegam com os tickets que os usam
