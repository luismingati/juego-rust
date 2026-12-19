# 02: Tributo e Relíquias equipáveis

**What to build:** no fim de toda run, a tela de fim mostra o Tributo: 3 Relíquias não possuídas, e o jogador escolhe uma, que entra no Perfil. No Conselho, o jogador vê a coleção e equipa Relíquias no seu Espaço (1 por enquanto). A Relíquia equipada vale desde o início da run. Esta fatia traz o catálogo de Relíquias Comuns com efeitos funcionando.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Catálogo de Relíquias com raridade, nome, descrição e arte; as 5 Comuns da spec com efeito
- [ ] `tribute_offer` puro: até 3 distintas, nunca possuídas; com menos de 3 disponíveis oferece o que houver; com nenhuma, o Tributo é pulado
- [ ] Tributo na tela de fim de Vitória e Derrota; a escolha é salva no Perfil na hora; "Jogar de novo" só depois de escolher (ou sem Tributo)
- [ ] Conselho lista as Relíquias conquistadas e permite equipar/desequipar até o número de Espaços
- [ ] Equipadas e últimas escolhas lembradas no Perfil
- [ ] Testes no `Sim`: run com cada Comum equipada começa com o efeito
- [ ] `JUEGO_DEMO=tribute` captura o Tributo
