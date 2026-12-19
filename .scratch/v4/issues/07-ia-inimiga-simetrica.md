# 07: IA inimiga simétrica e contorno pelas pontas

**What to build:** os inimigos seguem as mesmas regras das tropas. Cada Investida marcha em bloco e, ao avistar a Linha de frente aliada, monta a própria linha: guerreiros e lanceiros na frente, arqueiros e monges atrás com o comportamento de Retaguarda. Corredores ficam fora da linha desde o início. Quando um lado tem mais gente do que cabe na frente do choque, as sobras contornam pelas pontas da linha adversária procurando a Retaguarda. Isso vale para os dois lados.

**Blocked by:** 02 (Formação da Linha de frente), 04 (Retaguarda)

**Status:** done

- [x] Teste no `Sim`: uma Investida marcha em bloco e forma linha vertical ao avistar a frente aliada
- [x] Teste no `Sim`: arqueiros e monges inimigos ficam atrás da linha inimiga e recuam quando alcançados
- [x] Teste no `Sim`: com mais aliados do que cabem na frente, as sobras contornam pela ponta e chegam à Retaguarda inimiga
- [x] Teste no `Sim`: com mais inimigos do que cabem na frente, as sobras contornam pela ponta da linha aliada
- [x] A prioridade tropa, depois torre, depois castelo continua valendo para inimigos comuns
- [x] Captura de uma Batalha mostrando as duas linhas no choque

## Decisões

- A simetria é feita espelhando o eixo x (`units/side.rs`): o lado inimigo enxerga o campo como o jogador e reusa `form_line`, `read_battlefield`, `archer_target`, `retreat_point` e `refuge_point` sem cópia.
- As Investidas são reconhecidas por proximidade (agrupamento com o raio `threat_group_radius`), não por um identificador de geração; duas Investidas que se encontram viram uma linha só.
- Uma Investida forma linha quando algum membro avista um guerreiro ou lanceiro aliado a até `formation.sight` (7 tiles). Antes disso segue o cerco atual (tropa > torre > castelo; Sitiantes por `role_target`) ao passo do membro mais lento (`Pace`). Sitiantes com torre ou construção à vista ficam fora da linha.
- A linha inimiga não tem Zona de interceptação: avança até a frente aliada (`charge_spot`) e, no choque, segura no centro do choque, como a aliada.
- As sobras (vagas de reserva) só contornam depois que a frente do seu lado entra em contato; antes esperam na reserva. Procuram a Retaguarda mais próxima; sem Retaguarda adversária, caem sobre a ponta da linha.
- A regra de largura da frente ficou como está (largura casada com o tamanho da ameaça, de 3 a 6 colunas): a coluna funda das Investidas pequenas deixa de ficar parada porque as sobras agora contornam.
