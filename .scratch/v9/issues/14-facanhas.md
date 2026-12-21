# 14: Façanhas

**What to build:** três recordes de feito, mostrados na tela final, guardados no Perfil e listados na aba Crônicas: maior golpe, maior cadeia e mais ouro num Espólio.

**Blocked by:** 00 (Ponto único de dano), 09 (Aba Crônicas com o Códice)

**Status:** ready-for-agent

- [ ] A run registra o maior golpe: o dano de um acerto de tropa, Torre, Torreão ou Poder, depois das reduções e do Escudo, sem cortar pela vida que restava no alvo; a Exaustão não conta
- [ ] A run registra a maior cadeia: o número de abates das reações que descendem de um mesmo gatilho (um abate, a morte de uma tropa com Morte explosiva ou um Escudo quebrado com Retribuição), mesmo espalhados por vários quadros; a reação descartada pelo teto de pendentes só encerra a cadeia
- [ ] A run registra o maior total de ouro recebido num só Espólio, somando todas as fontes
- [ ] As telas de Vitória, Fim do reinado e Derrota mostram as três linhas com o valor da run
- [ ] A linha que superou o Perfil aparece destacada
- [ ] As Façanhas são gravadas no Perfil no mesmo ponto do recorde de dia; fechar o jogo no Reinado perde as duas coisas
- [ ] O Perfil ganha três chaves novas; um Perfil antigo abre com as Façanhas zeradas e mantém o resto; a versão do Perfil não muda
- [ ] A aba Crônicas mostra as três Façanhas ao lado do Códice
- [ ] Testes e capturas continuam com o Perfil em memória, sem tocar o disco
- [ ] Testes puros da contagem de cadeias e da leitura e escrita do Perfil com e sem as chaves novas
- [ ] Cenários no `Sim`: a run que supera uma Façanha a grava; a que não supera não mexe nela; morte por Exaustão não conta como golpe
- [ ] Demo de captura da tela final com uma Façanha batida; lista de demos do `CLAUDE.md` atualizada
- [ ] GDD e glossário atualizados: Façanha sai da seção "Planejado"
