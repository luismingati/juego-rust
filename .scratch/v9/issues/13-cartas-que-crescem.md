# 13: Cartas que crescem

**What to build:** três cartas Raras que acumulam valor permanente durante a run, sem teto (ADR 0002): Crônica de guerra (Decreto: dano a cada Onda eliminada sem Vazamento), Arena (Melhoria, Cruz: dano a cada 10 abates das construções na área) e Banco real (Decreto: renda fixa a cada Espólio em que os Juros batem o teto).

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Crônica de guerra cresce quando a Onda é eliminada sem Vazamento, inclusive pela Exaustão dos dois lados, e não cresce com Vazamento
- [x] Arena cresce a cada 10 abates das construções na Cruz, pela regra única de autoria; com Troféus, cada abate conta em dobro
- [x] O acumulado da Arena fica com ela e a acompanha quando ela troca de Lote (uma Melhoria só muda de Lote quando uma construção é movida para cima dela)
- [x] Banco real cresce em cada Espólio em que os Juros recebidos chegam ao teto; com a Lendária Tesouro do Rei, sem teto, não cresce; o Espólio passa a guardar se o teto foi atingido
- [x] Cópias repetidas do mesmo Decreto crescem juntas: o ganho de cada gatilho é multiplicado pelo número de cópias
- [x] Nenhuma das três tem teto de valor, e o acumulado vale a run inteira e é zerado na run nova
- [x] A Ficha mostra o acumulado da Arena e o efeito dela nas construções; o acumulado dos dois Decretos aparece na lista de Decretos ativos
- [x] Arena entra no Arquétipo de Abate e Banco real no de Ouro; os dois Decretos entram nas escolhas de Decreto
- [x] Preços de primeira estimativa no balanceamento
- [x] Cenários no `Sim` para o crescimento e o não crescimento de cada carta; testes puros do crescimento
- [x] GDD atualizado: a regra de crescimento e as três cartas no catálogo

## Notas da implementação

- As regras das três cartas ficam em `src/cards/growth.rs`. O acumulado da Crônica de guerra e do Banco real fica em `Decrees`, então some junto com os Decretos na run nova; o da Arena fica na própria Melhoria no Tabuleiro (`PlacedUpgrade::kills`), por isso acompanha a carta na troca de Lote.
- **Arena vale da Batalha seguinte em diante**: os abates são contados durante a Batalha e entram na carta quando ela acaba. O bônus das Melhorias já é calculado quando o Esquadrão sai, e mexer no Tabuleiro no meio da luta recriaria as construções.
- **Arena e Espelho**: o Espelho dá o mesmo dano na própria Cruz, e os abates das construções na área dele também contam na Arena copiada.
- O dano da Arena é um bônus somado em porcentagem, como o da Forja, e a Grande obra o amplia. A Crônica de guerra multiplica o dano das tropas junto dos outros Decretos; Torres não recebem.
- O Banco real soma na renda fixa a partir do Espólio seguinte. Com a Relíquia Pacto do Avarento ("sem renda fixa"), a renda dele também não entra.
- O Espólio passou a guardar `interest_capped`. Com o Tesouro do Rei ou com teto zero, é sempre falso.
- Uma cópia nova de um Decreto não multiplica o que já foi acumulado, só os gatilhos seguintes.
- Preço de primeira estimativa: 60 de ouro para as três, igual ao das outras Raras do ADR 0002.
- Além do pedido, a Ficha das construções com tropas mostra a linha "Dano acumulado" da Crônica de guerra. Demo nova `growth`, captura conferida (`JUEGO_OFFSCREEN=1`).
- `cargo clippy --all-targets` sem avisos e 1334 testes passando.
