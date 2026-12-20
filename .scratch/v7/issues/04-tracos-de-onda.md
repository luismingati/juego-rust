# 04: Traços de Onda

**What to build:** uma Onda pode ter Traços, regras extras que valem para todos os seus inimigos, independentes da Facção e do Papel.
- **Blindada**: recebe metade do dano de arqueiros e de Torres, inclusive o dano em área das flechas e das Torres. Poderes não são reduzidos.
- **Vingativa**: o inimigo explode ao morrer e fere as tropas num raio pequeno.
- **Regenerante**: o inimigo recupera uma fração da vida máxima por segundo.
- **Veloz**: +25% de velocidade e de cadência.
- **Profana**: a cura recebida pelas tropas vale metade.
- **Miserável**: abates não pagam ouro, inclusive o ouro extra de Tesouraria, Flechas de caça, Espólio de guerra e Aprimoramento do Mercado.
- As elites das rodadas 5 e 10 vêm com 1 Traço sorteado, mostrado no Espólio da rodada anterior. As outras rodadas ficam sem Traço até o ticket 05. O chefe nunca tem Traço.
- A prévia da Onda mostra o ícone, o nome e a regra de cada Traço, e os inimigos de uma Onda com Traço têm um tingimento próprio.

**Blocked by:** v6 completa (Onda inteira, IA simples, Formação e Grito)

**Status:** ready-for-agent

- [ ] Traço como valor do plano da Onda (0 a 2, diferentes entre si), com nome, texto de uma linha, ícone e cor
- [ ] Números de cada Traço no `Balance`
- [ ] Blindada pela redução de dano por tipo de atacante da v6, que hoje só reconhece o arqueiro: estendida às Torres e ao dano em área de Flechas de fogo, Flechas perfurantes e Torre incendiária
- [ ] Vingativa dentro do teto de reações em cadeia por quadro
- [ ] Regenerante, Veloz e Profana
- [ ] Miserável numa regra única consultada por todos os sistemas que pagam ouro por abate
- [ ] Testes no `Sim`, um por Traço: o Blindado perde metade da vida para flechas e o mesmo para corpo a corpo; o Vingativo fere a tropa ao lado ao morrer; o Regenerante recupera vida; o Veloz chega antes de um comum; na Profana a mesma cura recupera metade; na Miserável o abate não paga ouro
- [ ] Teste no `Sim`: as elites têm 1 Traço e o chefe não tem
- [ ] Prévia da Onda com os Traços; tingimento dos inimigos, que continua depois da troca de animação e do clarão de golpe
- [ ] GDD (Ondas) atualizado, sem o "teto de inimigos vivos" que a v6 removeu
