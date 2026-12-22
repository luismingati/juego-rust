# 14: A Provação na run e o que foi liberado nas telas finais

**What to build:** durante a run, o jogador vê qual Provação está valendo e a regra dela. Na Vitória, vê a marca nova e o que a Maestria acabou de liberar.

**Blocked by:** 01: A run guarda Casa, regra e Provação

**Bloqueio externo:** nenhum

**Área de código:** ui (topo da tela, telas finais), meta, debug (demo)

**Status:** done

- [x] O topo da tela mostra a Provação ao lado da Casa e do Brasão, com a regra inteira ao passar o mouse, no Planejamento, na Batalha e no Espólio; sem Provação, não aparece nada
- [x] A Casa no topo mostra a regra em vigor, com "alternativa" quando for o caso
- [x] As telas finais (Vitória, Derrota e fim do Reinado) mostram a Casa com a regra e a Provação da run
- [x] Na Vitória, a tela diz o que foi liberado agora: a regra alternativa na 1ª vitória com a Casa ou a carta exclusiva na 3ª, com o nome; nas outras vitórias, nada
- [x] A marca nova aparece quando a Provação é vencida pela primeira vez ou num Brasão maior; repetir num Brasão igual ou menor não a anuncia
- [x] Ganhar a sexta marca anuncia o título Coroa Inabalável
- [x] O aviso não some por causa da ordem em que o Perfil é gravado: um teste vence a run e confere o texto
- [x] A tela mais cheia (regra liberada, marca nova, Façanhas batidas e muitos Decretos) cabe em 1280×720
- [x] Demo nova `mastery-unlock` (Vitória que libera uma regra), na lista do `CLAUDE.md`; as demos atuais das telas finais continuam certas
- [ ] GDD: "Interface" e "Entre runs" atualizados

## Notas

- O que a Vitória liberou fica em `VictoryNews`, escrito no mesmo momento em que o Perfil é gravado; a tela só lê.
- A regra da Casa e a da Provação aparecem ao passar o mouse no topo, com o mesmo componente (`HudNote`).
