# 10: Medição e ajuste dos números

**What to build:** os números dos Poderes conferidos com o bot e ajustados, para eles valerem no Reinado sem decidirem a run sozinhos.

**Blocked by:** 05, 06, 07, 08 e 09 (os marcos de cada Poder)

**Área de código:** bot, core, documentação

**Status:** ready-for-agent

- [ ] O relatório mostra a vitória das runs que chegaram a cada marco, por Poder
- [ ] 1.000 runs por política com as mesmas seeds da base, em `.scratch/v11/relatorio-final.txt`
- [ ] Vitória por política dentro das faixas da v10
- [ ] Nenhum Poder sozinho muda a vitória da gulosa em mais de 15 pontos
- [ ] No máximo 10% das runs que venceram passam da rodada 50
- [ ] O golpe do Esquadrão mais forte no dia 34 é medido e entra no lugar da estimativa de 900 da spec
- [ ] Se um número mudar, mudam juntos a carta, o GDD e a spec, e a medição é repetida
- [ ] A demo `horde` em release, com Explosão e Incêndio de 20 cópias, mantém o FPS de antes, com os dois valores anotados aqui
- [ ] Tabela "Dificuldade" do GDD e `CLAUDE.md` atualizados

## Notas para quem implementa

- O bot raramente junta 20 cópias de um Poder. Se houver poucas runs num marco, dizer isso no relatório em vez de tirar conclusão delas; para medir um Poder sozinho, começar a run já com as cópias dele.
