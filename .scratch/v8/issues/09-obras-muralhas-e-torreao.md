# 09: Obras: Muralhas e Torreão

**What to build:** clicar no Castelo no Planejamento abre as Obras, melhorias permanentes na run compradas direto com ouro desde a rodada 1. Este ticket entrega o painel e as duas de defesa: Muralhas reforçadas e Torreão.

**Blocked by:** 08 (Níveis sem limite)

**Status:** done

- [x] O painel abre no clique do Castelo, no mesmo estilo do painel da construção, com efeito, preço e quantidade comprada de cada Obra
- [x] Muralhas: +25% da vida máxima original e cura do mesmo valor; 80 de ouro, +40 a cada compra; somam direito com o Brasão e as Relíquias que mexem na vida do castelo
- [x] Torreão: o castelo atira como uma Torre de nível 1, e cada compra seguinte vale um nível de Torre; 120 de ouro, +60 a cada compra
- [x] O Torreão só atira depois do Grito, não recebe Melhorias, e o relatório da Batalha mostra o dano e os abates do Castelo
- [x] Sem ouro, a compra é recusada e aparece apagada
- [x] As Obras são zeradas na run nova; demo de captura do painel; GDD atualizado

## Notas da implementação

- A regra fica em `buildings/works.rs`: `Work` (o catálogo, na ordem de `Work::ALL`), `Works` (quantidade comprada, zerada na run nova), mensagem `BuyWork(work)`, preço, recusas e efeito. Os números estão em `Balance::works`.
- `WorkTerms::limit` já atende Obras de compra única: com `Some(1)`, a segunda compra é recusada e o painel mostra "Concluída" sem preço. Uma Obra nova precisa de um valor em `Work::ALL`, nome, termos, texto do ganho e um braço em `buy_works`; quem aplica o efeito lê `Works::has` ou `Works::count`.
- "Vida máxima original" é a vida com que o castelo começa a run, já com Relíquias e Brasão. Ela sai de `founding_castle_health`, usada também para criar o castelo; o antigo `weaken_castle` do Brasão saiu.
- O Torreão põe no castelo os mesmos componentes da Torre, com o mesmo alcance (7 tiles, do centro do castelo). Por isso ele só acerta quem chega perto do castelo, como Corredores e Sitiantes, e não alcança a Linha central. O ticket 14 deve medir se o preço compensa.
- Relatório da Batalha: a contagem passou a ser por `ReportSource` (`Lot` ou `Castle`). A linha do Castelo só aparece com o Torreão. A estatística "maior dano" da tela final continua só com construções do Tabuleiro.
- Painel em `ui/works_panel.rs`, com o painel genérico do ticket 08. Demo: `JUEGO_DEMO=works`.
