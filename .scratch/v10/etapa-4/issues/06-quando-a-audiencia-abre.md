# 06: Quando a Audiência abre

**What to build:** a Audiência continua no Reinado, a cada 5 rodadas a partir da 18, e nunca cai em dia de Chefe, revanche ou recompensa: espera o primeiro dia livre.

**Blocked by:** 05 (A Audiência abre, com o Mercador)

**Bloqueio externo:** nenhum

**Encaixe:** (o atraso do Segundo amanhecer é o ticket 19)

**Área de código:** rounds

**Status:** ready-for-agent

- [ ] Uma função pura recebe a rodada, o calendário, a história dos Chefes e as Audiências já feitas, e diz se há uma hoje
- [ ] Vencem nas rodadas 3, 8, 13, 18, 23 e assim por diante; o dia ocupado adia para o primeiro livre, sem mudar a data das próximas
- [ ] Se outra vencer durante a espera, as duas viram uma só
- [ ] Dia de Chefe, de revanche e dia da recompensa de um Chefe contam como ocupados
- [ ] Num Reinado longo, depois de todos os visitantes, a lista recomeça, e a Vidente fica fora dela
- [ ] Cenários no `Sim`: revanche no dia 18 adia a Audiência; duas vencidas abrem uma; no dia 16, com recompensa do Chefe, não abre
- [ ] Testes puros cobrem a queda do Chefe nas rodadas 15, 17, 18 e 19 e um Chefe que sobrevive até a 24
- [ ] GDD: os dias da Audiência vão para a seção definitiva, com o calendário
