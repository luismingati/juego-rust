# 20: Bot com Pacto forçado e relatório

**What to build:** o comando do bot ganha uma opção que obriga a usar um Pacto, para medir o que a gulosa e a poupadora recusam. O relatório mostra a taxa de escolha de cada Pacto.

**Blocked by:** 11 (Escolha do alvo, com o Esquadrão do Desertor)

**Bloqueio externo:** etapa 8, 15 (O bot joga com uma Provação forçada)

**Área de código:** bot, comando do bot, rounds (sorteio do visitante)

**Status:** done

- [x] Um argumento novo recebe a chave do Pacto; chave desconhecida dá erro com a lista das que existem
- [x] Com o argumento, o visitante do Pacto vem na primeira Audiência em que ele cabe, a política o aceita e sorteia o alvo; as outras Audiências seguem a regra normal da política
- [x] O Pacto da Vidente só pode ser forçado na primeira Audiência; se não couber, a run segue sem ele
- [x] O relatório compara a taxa de vitória com a da mesma política sem forçar, nas mesmas seeds, diz a diferença em pontos e em quantas runs o Pacto aconteceu
- [x] O relatório comum ganha, por Pacto, quantas vezes foi oferecido e a taxa de escolha
- [x] O argumento e o relatório tratam "o que é forçado" de forma geral, para receber Presságio e Provação sem mudar o formato
- [x] O catálogo é lido de uma lista só: Pacto que entrar depois já pode ser forçado
- [x] Testes: forçar um Pacto o aceita quando cabe; nunca cabendo, a run termina e conta zero; a mesma seed dá a mesma run; sem o argumento, as runs não mudam
- [ ] (GDD feito; o texto do `CLAUDE.md` está em `.scratch/v10/demos/bot-pacto.md`, para o coordenador) `CLAUDE.md` documenta o argumento e as linhas novas do relatório; GDD: a linha da Audiência e a opção de forçar vão para a parte definitiva do Bot

## Notas

- O argumento é o mesmo `--force` da Provação. Ele aceita a chave do Pacto, como `agiota-ouro`, e pode ser repetido: uma Provação e um Pacto na mesma run.
- A comparação diz em quantas runs o Pacto aconteceu; o relatório comum lista todos os Pactos com oferecidos, aceitos e vitórias.
- O texto do `CLAUDE.md` fica para o coordenador, com a frase em `.scratch/v10/demos/bot-pacto.md`.
