# 07: IA inimiga simétrica e contorno pelas pontas

**What to build:** os inimigos seguem as mesmas regras das tropas. Cada Investida marcha em bloco e, ao avistar a Linha de frente aliada, monta a própria linha: guerreiros e lanceiros na frente, arqueiros e monges atrás com o comportamento de Retaguarda. Corredores ficam fora da linha desde o início. Quando um lado tem mais gente do que cabe na frente do choque, as sobras contornam pelas pontas da linha adversária procurando a Retaguarda. Isso vale para os dois lados.

**Blocked by:** 02 (Formação da Linha de frente), 04 (Retaguarda)

**Status:** ready-for-agent

- [ ] Teste no `Sim`: uma Investida marcha em bloco e forma linha vertical ao avistar a frente aliada
- [ ] Teste no `Sim`: arqueiros e monges inimigos ficam atrás da linha inimiga e recuam quando alcançados
- [ ] Teste no `Sim`: com mais aliados do que cabem na frente, as sobras contornam pela ponta e chegam à Retaguarda inimiga
- [ ] Teste no `Sim`: com mais inimigos do que cabem na frente, as sobras contornam pela ponta da linha aliada
- [ ] A prioridade tropa, depois torre, depois castelo continua valendo para inimigos comuns
- [ ] Captura de uma Batalha mostrando as duas linhas no choque
