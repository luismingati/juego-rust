# 08: Níveis sem limite

**What to build:** clicar numa construção, sem carta selecionada, abre um painel com "Mover" e "Subir nível". Do nível 3 em diante, o jogador paga ouro e sobe quantas vezes quiser, sem carta. Do 1 ao 3 continua por carta.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] O painel mostra "Mover (preço)" e "Subir nível (preço)" com o ganho; clique direito e Esc fecham; Mover funciona como antes
- [x] Com uma carta selecionada, o clique continua jogando a carta
- [x] O nível 4 custa 100, e cada nível seguinte custa 50 a mais
- [x] Cada nível acima do 3 multiplica vida e dano das tropas (ou o dano da Torre) por 1,25; no Monastério também a cura, e no Mercado soma renda
- [x] O Alojamento não passa do 3, e o número de tropas não cresce acima do 3
- [x] Abaixo do nível 3, ou com Aprimoramento ou Especialização pendente, o painel explica por que não sobe
- [x] Cartas de construção de nível 3 ou mais continuam sem peso de subir; Fusões que pedem nível 3 aceitam níveis maiores, e a construção Lendária também sobe
- [x] A Ficha e o Tabuleiro mostram qualquer nível
- [x] Demo de captura do painel; GDD atualizado

## Notas da implementação

- A regra fica em `board/raising.rs`: mensagem `RaiseConstruction { lot }`, preço, recusas e ganho. Os números estão em `ConstructionBalance::raising`.
- `MAX_LEVEL` virou `MAX_CARD_LEVEL`, porque o 3 agora só limita as cartas.
- `TroopRank` ganhou `healing`, que vale para a cura do monge, a Cura em área e o Relicário. A cura do Decreto Mártires não cresce.
- O visual do painel é genérico (`ui/action_panel.rs`): quem usa cria uma entidade com `action_panel()`, preenche `ActionPanel` com título, âncora no mundo e ações, e ouve `ActionPressed`. O painel da construção (`ui/construction_panel.rs`) é o primeiro uso; o do Castelo pode ser o segundo.
- Clicar abre o painel ao soltar o botão. Arrastar uma construção para outro Lote continua movendo direto. O painel fica aberto depois de subir, para comprar vários níveis seguidos, e um clique fora também fecha.
- Com Aprimoramento ou Especialização pendente, a tela de escolha cobre o Planejamento e fecha o painel. A explicação existe na regra e no conteúdo do painel, mas no jogo a tela de escolha aparece antes dela.
- A fita do Tabuleiro usa algarismos romanos para qualquer nível, e a construção Lendária passou a mostrar o nível depois do nome.
- Demo: `JUEGO_DEMO=levels`.
