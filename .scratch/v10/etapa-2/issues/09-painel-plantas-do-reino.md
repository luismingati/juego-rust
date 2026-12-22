# 09: Painel "Plantas do reino" e o contorno

**What to build:** um botão acima do Tabuleiro, à esquerda, abre os quatro desenhos com o bônus de cada um. Enquanto o painel está aberto, todas as Plantas formadas ficam contornadas; com ele fechado, o contorno aparece ao formar uma Planta e ao passar o mouse ou tocar numa construção dela.

**Blocked by:** 01 (Leitura das Plantas)

**Bloqueio externo:** nenhum

**Área de código:** ui, board (view), debug

**Status:** done

- [x] O botão "Plantas do reino" aparece no Planejamento desde a primeira run, acima do Tabuleiro e à esquerda, em todos os tamanhos do 3×3 ao 5×5
- [x] O painel mostra as quatro Plantas, cada uma com desenho, nome, cor própria e bônus; os números vêm do balanceamento e do nível atual da Planta, e as trocas do Monastério e da Torre estão escritas
- [x] O painel fecha pelo botão, por Esc e ao começar a Batalha, e segue as regras dos outros painéis abertos
- [x] Com o painel aberto, cada Planta formada tem um contorno em volta do desenho inteiro, na cor do tipo; sobreposições continuam legíveis
- [x] Com o painel fechado, passar o mouse ou tocar numa construção contorna as Plantas em que ela está, junto da Ficha; formar uma Planta mostra o contorno por um instante
- [x] O contorno convive com os destaques atuais (Lote válido, Área de influência, sobe de nível, origem da Ficha) e some na Batalha
- [x] Demo `plans`: painel aberto num Tabuleiro 5×5 com as quatro Plantas formadas
- [x] Captura conferida contra a versão A do protótipo em `.scratch/v10/prototipos/tabuleiro.html`, sem cobrir a Mão nem a prévia da Onda
- [x] Testes: o texto do bônus de cada Planta e quais Plantas são contornadas com o painel aberto, fechado e com o mouse sobre um Lote
- [ ] GDD (Interface) e a lista de demos do CLAUDE.md atualizados _(documentos: feitos de uma vez no fim da etapa)_
