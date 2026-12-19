# 17: Poderes

Spec: [MVP jogável](../spec.md)

**What to build:** Os 6 Poderes do GDD passam a funcionar. O jogador tem até 4 espaços com teclas 1–4; escolher de novo um Poder que já tem aumenta seus usos por rodada; ao escolher um 5º, precisa descartar um dos 4 ou desistir. Usar: tecla ou botão e, se precisar, clique no alvo no mapa; botão direito ou Esc cancela. Usáveis na Preparação e no Cerco; os usos recarregam no início de cada Preparação. A barra de comando mostra os espaços com usos restantes e o selo "recarrega próx. rodada".

**Blocked by:** 15

**Status:** done

- [x] Teste de simulação: cada Poder aplica seu efeito (dano em área, buff temporário, coleta em dobro, cura em área, fogo contínuo, explosão).
- [x] Teste de simulação: usos esgotam e recarregam na Preparação seguinte.
- [x] Teste de simulação: escolher o mesmo Poder aumenta os usos; o 5º exige descarte.
- [x] No jogo, os efeitos usam as animações do pacote e a mira mostra a área.

**Notas de implementação:**

- Lógica em `src/powers.rs`: `PowerCharges` (usos gastos por espaço; espaço trocado volta cheio), ordem `OrderKind::UsePower { slot, target }`, `WarCryBuff` (consultado em `combat.rs` e `units.rs`), `HarvestBoost` (consultado na entrega em `economy.rs`), `Wildfire` (dano contínuo), `DeclinePendingPower` (desistir do 5º Poder).
- A recarga é a mensagem `RechargePowers`: o ciclo da rodada (ticket 09) deve escrevê-la no início de cada Preparação. Até lá, os usos só recarregam por ela (os testes a chamam direto).
- Visual e input em `src/powers_view.rs`: painel 2×2 no canto inferior direito, teclas 1–4, mira com círculo da área, F6 dá Chuva de flechas, Grito de guerra, Colheita e Cura divina; Shift+F6 dá Incêndio e Explosão (testa o descarte). `JUEGO_DEMO=powers` mostra os efeitos na captura.
