# 05: Doutrinas da Torre

**What to build:** a Torre entra na árvore com as suas 6 Doutrinas e Ápices: Chão em chamas, Estopim, Saraivada, Aquecimento, Alarme e Sentinela (tabela na seção 11 do GDD).

**Blocked by:** 01 (Doutrina e Ápice na Arquearia)

**Status:** ready-for-agent

- [ ] A Torre de nível 5 com Especialização abre a escolha com as 2 Doutrinas dela, e o nível 8 dá o Ápice
- [ ] Chão em chamas deixa o chão atingido queimando pelo tempo do efeito, com marca visível; fere e deixa em chamas quem passa
- [ ] Estopim faz explodir em área o inimigo que morre em chamas, dentro do teto de reações em cadeia por quadro
- [ ] Saraivada: a cada N disparos, o seguinte atinge 3 alvos
- [ ] Aquecimento acumula dano a cada disparo seguido no mesmo alvo e zera ao trocar de alvo; a Ficha mostra o acumulado durante a Batalha
- [ ] Alarme marca Corredores e Sitiantes no alcance, que recebem mais dano de todas as fontes
- [ ] Sentinela aumenta o alcance e estende o dano dobrado da Torre de vigia aos Corredores (a Torre já mira Corredores e Sitiantes primeiro)
- [ ] O Torreão não ganha Doutrina; a Blindada continua reduzindo o dano da Torre, inclusive o dos efeitos novos
- [ ] Cada Ápice amplifica a Doutrina conforme a tabela; números na estrutura de balanceamento das Doutrinas
- [ ] Um cenário no `Sim` por Doutrina mostra o efeito na Batalha
- [ ] GDD atualizado com as Doutrinas da Torre na seção definitiva
