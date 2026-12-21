# 05: Doutrinas da Torre

**What to build:** a Torre entra na árvore com as suas 6 Doutrinas e Ápices: Chão em chamas, Estopim, Saraivada, Aquecimento, Alarme e Sentinela (tabela na seção 11 do GDD).

**Blocked by:** 01 (Doutrina e Ápice na Arquearia)

**Status:** done

- [x] A Torre de nível 5 com Especialização abre a escolha com as 2 Doutrinas dela, e o nível 8 dá o Ápice
- [x] Chão em chamas deixa o chão atingido queimando pelo tempo do efeito, com marca visível; fere e deixa em chamas quem passa
- [x] Estopim faz explodir em área o inimigo que morre em chamas, dentro do teto de reações em cadeia por quadro
- [x] Saraivada: a cada N disparos, o seguinte atinge 3 alvos
- [x] Aquecimento acumula dano a cada disparo seguido no mesmo alvo e zera ao trocar de alvo; a Ficha mostra o acumulado durante a Batalha
- [x] Alarme marca Corredores e Sitiantes no alcance, que recebem mais dano de todas as fontes
- [x] Sentinela aumenta o alcance e estende o dano dobrado da Torre de vigia aos Corredores (a Torre já mira Corredores e Sitiantes primeiro)
- [x] O Torreão não ganha Doutrina; a Blindada continua reduzindo o dano da Torre, inclusive o dos efeitos novos
- [x] Cada Ápice amplifica a Doutrina conforme a tabela; números na estrutura de balanceamento das Doutrinas
- [x] Um cenário no `Sim` por Doutrina mostra o efeito na Batalha
- [x] GDD atualizado com as Doutrinas da Torre na seção definitiva

## Notas da implementação

- As 6 Doutrinas ficam em `board/tower_doctrines.rs`, com os números em `BoardBalance.doctrines.tower`; `doctrine_options` devolve sempre as 2 Doutrinas, porque as 15 Especializações já têm as suas.
- **Chão em chamas**: `BurningGround`, raio de 1 tile, golpe da Torre a cada 0,5 s por 15% do dano do disparo. Um disparo da mesma Torre a menos de meio raio renova o fogo em vez de somar.
- **Estopim**: gatilho `DeathTrigger::FireBlast` na fila de reações (respeita o teto por passo), com o dano de um disparo da Torre em 1,25 tile (2,5 no Ápice). Não põe fogo: só explode de novo quem já queimava. A tabela não dava número para o dano nem o raio.
- **Saraivada**: conta os disparos da Torre e não zera entre Batalhas. `tower_targets` ordena os alvos pela mesma prioridade de antes.
- **Aquecimento**: `HeatedAim` guarda os disparos seguidos por alvo, o que também serve à Torre que atira em todos ao mesmo tempo. Zera ao trocar de alvo, no começo e no fim da Batalha. A Ficha mostra "Dano no mesmo alvo +45% Aquecimento" (`BattleTally` leva abates e calor para a Ficha).
- **Alarme e Fornalha** dividem a `Vulnerability` única do alvo: `(1 + soma das Fornalhas) × (1 + soma dos Alarmes no alcance)`, em `board/exposure.rs`. O alcance do Alarme é o da Torre, com o Farol.
- **Sentinela** entra em `amplified_construction_boost` como bônus de alcance, que soma com o Farol, e a Ficha a cita.
- A Blindada reduz os efeitos novos porque todos levam a Torre como fonte. O Torreão não passa por `equip_doctrine`.
- Demo nova: `doctrine-marks`, com as marcas dos tickets 01, 03, 04 e 05. A captura mostrou que o fogo no chão ficava atrás do gramado; corrigido.
