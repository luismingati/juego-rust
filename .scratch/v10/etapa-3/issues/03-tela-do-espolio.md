# 03: A nova tela do Espólio

**What to build:** a escolha do inimigo ocupa a tela, com uma carta grande por Facção. O resultado do dia vira uma barra no topo, e uma gaveta guarda o relatório completo. Segue a versão C do protótipo do Espólio.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Encaixe:** A tela só deixa lugar para a faixa da Guerra (etapa 4), o Embargo e a Arca (etapa 5) e os textos escondidos (etapa 6).

**Área de código:** ui, rounds

**Status:** ready-for-agent

- [ ] A barra do topo mostra o ouro total, as três maiores fontes, a melhor construção com os abates dela e o botão "Ver tudo". A escolha da melhor construção e das fontes são funções puras, com caso sem nenhuma construção que lutou
- [ ] "Ver tudo" abre a gaveta com o ouro por fonte, o Vazamento e o relatório de todas as construções; "Fechar" fecha. A gaveta cobre as cartas, e um clique nela não escolhe inimigo. Com 25 construções tudo cabe ou rola
- [ ] Se houve Vazamento, o aviso aparece sem precisar abrir a gaveta
- [ ] Cada carta mostra, de cima para baixo: nome na cor da Facção, composição, Força extra quando houver, Traços com a regra escrita (ou "Sem Traço", com "Só os permanentes" quando for o caso) e prêmio, com espaço para o conjunto do ticket 04
- [ ] Um clique na carta escolhe e segue, como hoje, com o mesmo destaque ao passar o mouse. As cartas ficam centralizadas com uma, duas ou três opções
- [ ] No dia de inimigo fixo há uma carta só, com "Continuar", e Espaço também continua. Antes da elite, a carta mostra o Decreto entre 3 como prêmio. A contagem que segue sozinha para enquanto a gaveta está aberta
- [ ] A tela cabe em 1280×720 sem cortar texto
- [ ] Demo `spoils` atualizada e `spoils-drawer` nova; a demo `traits` continua funcionando na tela nova. Capturas conferidas, inclusive a da carta única
- [ ] Cenários no `Sim` da escolha do inimigo continuam passando; a contagem parada com a gaveta aberta tem teste
- [ ] GDD: a parte já pronta de "Tela do Espólio" vai para a Interface. `CLAUDE.md` lista as demos
