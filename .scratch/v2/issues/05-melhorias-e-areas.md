# 05: Melhorias e Áreas de influência

Spec: [Reino de cartas](../spec.md)

**What to build:** Entram as cartas de Melhoria.
- São colocadas em Lote vazio e afetam as construções na sua Área de influência (Cruz, Diagonais, Linha, Coluna, Anel).
- Ao posicionar, o Tabuleiro destaca a área.
- Efeitos iguais se somam.
- Catálogo:

  | Melhoria | Área | Efeito |
  |---|---|---|
  | Forja | Cruz | +dano |
  | Estandarte | Linha | +velocidade |
  | Altar | Diagonais | regeneração |
  | Muralha | Coluna | +vida |
  | Cemitério | Anel | mortos voltam uma vez por Batalha |
  | Oficina | Cruz | +cadência |
  | Farol | Coluna | +alcance |
  | Tesouraria | Anel | abates dão +ouro |

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] Testes puros: cada formato de área em tabuleiros 3×3 e 5×5, incluindo as bordas; soma de efeitos.
- [ ] Teste de simulação: uma Forja em Cruz aumenta o dano só das construções adjacentes.
- [ ] Teste de simulação: o Cemitério ressuscita cada tropa uma vez por Batalha.
- [ ] Captura com a área destacada ao posicionar.
