# 08: Velocidade, Poderes e Dádivas

Spec: [Reino de cartas](../spec.md)

**What to build:** Três ajustes que fecham a Batalha e as cartas restantes.
- **Velocidade**: botão e tecla Espaço alternam 1×/2×/4× durante a Batalha; o Planejamento roda em 1×.
- **Poderes**:
  - viram cartas da Mão que ocupam um dos 4 espaços;
  - jogar de novo um Poder que já está num espaço aumenta os usos;
  - o 5º Poder exige descartar um;
  - os usos são gastos na Batalha e recarregam a cada rodada.
- **Dádivas**: Reparo do castelo e Baú de ouro se aplicam na hora.
- **Chefe**: no golpe final contra ele, há um instante de câmera lenta.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Teste de simulação: em 4× a Batalha termina 4 vezes mais rápido em tempo real e com o mesmo resultado (mesma seed).
- [ ] Teste de simulação: jogar o mesmo Poder 2 vezes aumenta os usos; o 5º exige descarte.
- [ ] Teste de simulação: as Dádivas aplicam o efeito na hora.
