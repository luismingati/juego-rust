# 14: Façanhas

**What to build:** três recordes de feito, mostrados na tela final, guardados no Perfil e listados na aba Crônicas: maior golpe, maior cadeia e mais ouro num Espólio.

**Blocked by:** 00 (Ponto único de dano), 09 (Aba Crônicas com o Códice)

**Status:** done

- [x] A run registra o maior golpe: o dano de um acerto de tropa, Torre, Torreão ou Poder, depois das reduções e do Escudo, sem cortar pela vida que restava no alvo; a Exaustão não conta
- [x] A run registra a maior cadeia: o número de abates das reações que descendem de um mesmo gatilho (um abate, a morte de uma tropa com Morte explosiva ou um Escudo quebrado com Retribuição), mesmo espalhados por vários quadros; a reação descartada pelo teto de pendentes só encerra a cadeia
- [x] A run registra o maior total de ouro recebido num só Espólio, somando todas as fontes
- [x] As telas de Vitória, Fim do reinado e Derrota mostram as três linhas com o valor da run
- [x] A linha que superou o Perfil aparece destacada
- [x] As Façanhas são gravadas no Perfil no mesmo ponto do recorde de dia; fechar o jogo no Reinado perde as duas coisas
- [x] O Perfil ganha três chaves novas; um Perfil antigo abre com as Façanhas zeradas e mantém o resto; a versão do Perfil não muda
- [x] A aba Crônicas mostra as três Façanhas ao lado do Códice
- [x] Testes e capturas continuam com o Perfil em memória, sem tocar o disco
- [x] Testes puros da contagem de cadeias e da leitura e escrita do Perfil com e sem as chaves novas
- [x] Cenários no `Sim`: a run que supera uma Façanha a grava; a que não supera não mexe nela; morte por Exaustão não conta como golpe
- [x] Demo de captura da tela final com uma Façanha batida; lista de demos do `CLAUDE.md` atualizada
- [x] GDD e glossário atualizados: Façanha sai da seção "Planejado"

## Notas da implementação

- **Registro da run**: `src/meta/feats.rs` (`RunFeats`), zerado no reinício. O golpe lê a mensagem `DamageDealt`, que já vem depois das reduções e do Escudo; só contam acertos da tropa, Torre, Torreão e Poder em inimigos. Reações e Exaustão ficam de fora.
- **Cadeias**: `src/units/chains.rs`. Cada abate abre uma cadeia ou alonga a que o causou; o gatilho pendente leva o número da cadeia. O abate inicial não entra na conta. A morte de uma tropa e o Escudo quebrado abrem sempre uma cadeia nova; as explosões do Traço Vengativo não levam cadeia.
- **Perfil**: chaves `strongest_hit`, `longest_chain` e `richest_spoils`; ausentes viram zero e a versão continua 1.
- **Tela final**: com as três linhas, a tela do Fim do reinado e a de Derrota passavam da altura da janela; os espaços do painel foram apertados e agora cabem em 720 px. A comparação é feita antes de o Perfil ser gravado, senão nada apareceria batido.
- **Capturas**: `feats` (só a cadeia batida), `victory`, `defeat` e `chronicles` conferidas.
- **Limite conhecido**: o dano extra contra Corredores e Sitiantes (Caça, Emboscada, Vigia e Sentinela) chega como um segundo acerto, separado do golpe, então o Maior golpe registra o maior dos dois, não a soma.
