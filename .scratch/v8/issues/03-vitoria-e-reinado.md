# 03: Vitória e Reinado

**What to build:** derrotar o chefe da rodada 15 grava a Vitória na hora e abre "Encerrar" ou "Continuar reinando". Quem continua recebe o Espólio e segue até o castelo cair ou até encerrar pela Pausa, com Ondas que aceleram e um chefe a cada 5 rodadas. Neste ticket o chefe ainda é o lanceiro atual. A Vitória vira um marco, separado do fim da run (ver "Fim da run", "Calendário" e "Curva do Reinado" na spec).

**Blocked by:** 01 ("Dia" na tela)

**Status:** ready-for-agent

- [ ] Derrotar o chefe da 15 grava uma vez a vitória, o Brasão e os marcos, antes de o jogador escolher
- [ ] Encerrar na tela de Vitória entrega o Tributo e volta ao Conselho
- [ ] "Continuar reinando" leva ao Espólio com o ouro do dia e a escolha de Facção para a rodada 16
- [ ] O castelo cair no Reinado mantém a Vitória, conta uma run só, entrega um Tributo só, e a tela final mostra "venceu" e o dia alcançado
- [ ] No Reinado a Pausa tem "Encerrar reinado", que entrega o Tributo; antes da Vitória o botão não existe
- [ ] O desempenho do Tributo conta a vitória e todas as rodadas vencidas
- [ ] O recorde aparece no Conselho e na tela final, e Perfis antigos continuam carregando
- [ ] O calendário é uma função pura: chefe em 15, 20, 25..., respiro na rodada seguinte à morte do chefe, sem elites no Reinado; até a 14 nada muda
- [ ] Da 16 em diante o orçamento e a vida crescem de forma composta, com números próprios no `Balance`, e a curva até a 15 fica igual
- [ ] A câmera lenta do golpe final vale para todos os chefes
- [ ] Demo de captura da tela de Vitória com as duas opções; GDD atualizado (Batalha, Ondas, Entre runs e a lista de depois do MVP)
