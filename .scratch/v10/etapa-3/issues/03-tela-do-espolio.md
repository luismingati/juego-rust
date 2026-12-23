# 03: A nova tela do Espólio

**What to build:** a escolha do inimigo ocupa a tela, com uma carta grande por Facção. O resultado do dia vira uma barra no topo, e uma gaveta guarda o relatório completo. Segue a versão C do protótipo do Espólio.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Encaixe:** A tela só deixa lugar para a faixa da Guerra (etapa 4), o Embargo e a Arca (etapa 5) e os textos escondidos (etapa 6).

**Área de código:** ui, rounds

**Status:** done

- [x] A barra do topo mostra o ouro total, as três maiores fontes, a melhor construção com os abates dela e o botão "Ver tudo". A escolha da melhor construção e das fontes são funções puras, com caso sem nenhuma construção que lutou
- [x] "Ver tudo" abre a gaveta com o ouro por fonte, o Vazamento e o relatório de todas as construções; "Fechar" fecha. A gaveta cobre as cartas, e um clique nela não escolhe inimigo. Com 25 construções tudo cabe ou rola
- [x] Se houve Vazamento, o aviso aparece sem precisar abrir a gaveta
- [x] Cada carta mostra, de cima para baixo: nome na cor da Facção, composição, Força extra quando houver, Traços com a regra escrita (ou "Sem Traço", com "Só os permanentes" quando for o caso) e prêmio, com espaço para o conjunto do ticket 04
- [x] Um clique na carta escolhe e segue, como hoje, com o mesmo destaque ao passar o mouse. As cartas ficam centralizadas com uma, duas ou três opções
- [x] No dia de inimigo fixo há uma carta só, com "Continuar", e Espaço também continua. Antes da elite, a carta mostra o Decreto entre 3 como prêmio. A contagem que segue sozinha para enquanto a gaveta está aberta
- [x] A tela cabe em 1280×720 sem cortar texto
- [x] Demo `spoils` atualizada e `spoils-drawer` nova; a demo `traits` continua funcionando na tela nova. Capturas conferidas, inclusive a da carta única
- [x] Cenários no `Sim` da escolha do inimigo continuam passando; a contagem parada com a gaveta aberta tem teste
- [x] GDD: a parte já pronta de "Tela do Espólio" vai para a Interface. `CLAUDE.md` lista as demos

## Notas

- A melhor construção é a que causou mais dano, com os abates dela; é a primeira linha do relatório.
- O Espaço continua mesmo com a gaveta aberta; só a contagem sozinha para.
- O prêmio "1 Decreto entre 3" aparece também no Chefe e na revanche, que dão a mesma escolha.
- Demo extra `spoils-fixed`, para a carta única.
- GDD e `CLAUDE.md` ficam para o fechamento da etapa.
