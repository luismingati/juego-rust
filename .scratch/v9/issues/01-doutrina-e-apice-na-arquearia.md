# 01: Doutrina e Ápice na Arquearia

**What to build:** a regra inteira da árvore com uma construção só. Pagar o nível 5 de uma Arquearia com Especialização abre a escolha de 1 entre 2 Doutrinas; o nível 8 dá o Ápice, que amplifica a Doutrina. A tela de Especialização passa a mostrar as Doutrinas de cada opção e o painel da construção desenha a árvore. Inclui as 6 Doutrinas da Arquearia: Brasa, Fornalha, Ricochete, Ponta pesada, Cabeça a prêmio e Abate limpo (tabela na seção 11 do GDD).

**Blocked by:** 00 (Ponto único de dano)

**Status:** ready-for-agent

- [ ] Pagar o nível 5 de uma Arquearia com Especialização abre a escolha com as 2 Doutrinas daquela Especialização, na mesma tela da Especialização, e bloqueia a Batalha até a escolha
- [ ] A Doutrina é a última da fila de escolhas do Planejamento; uma escolha fora da vez é recusada; a construção com Doutrina pendente recusa subir de nível
- [ ] Os níveis 5 e 8 custam o preço normal do nível e dão o ×1,25 de sempre
- [ ] No nível 8 a construção ganha o Ápice sem tela de escolha, com um aviso visível no Tabuleiro, e o efeito da Doutrina fica mais forte
- [ ] O dano de fogo (Flechas de fogo, Torre incendiária e o Poder Incêndio) deixa o inimigo em chamas por alguns segundos, com um tom próprio; a marca não causa dano e não muda os números das cartas antigas; o Chefe também fica em chamas
- [ ] As 6 Doutrinas da Arquearia e seus Ápices têm o efeito da tabela na Batalha, com os números numa estrutura de balanceamento própria
- [ ] O Abate limpo não mata o Chefe; a Fornalha vale para tropas, Torres, Torreão, Poderes e explosões; Brasa e Ricochete respeitam o teto de reações em cadeia por quadro; morte por Exaustão não dispara Doutrina
- [ ] A Doutrina entra na tela de escolha como mais uma origem de opções, ao lado das quatro que já existem
- [ ] Os abates causados por Doutrina seguem a regra única de autoria
- [ ] Cada Arquearia guarda a sua Doutrina; mover a construção não mexe nela; a Lendária escolhe Doutrina e mantém o efeito Lendário
- [ ] Mercado, Alojamento e as construções ainda sem Doutrinas publicadas não abrem a escolha
- [ ] A tela de Especialização lista, embaixo de cada opção, as 2 Doutrinas dela; a opção de Doutrina mostra também o texto do Ápice
- [ ] O painel da construção desenha a árvore (Aprimoramento, Especialização, Doutrinas e Ápice), com o caminho percorrido aceso e o nível de cada marco; a Ficha mostra a Doutrina e o Ápice
- [ ] Cenários no `Sim` para a escolha, o bloqueio, a ordem da fila, o Ápice e o efeito de cada Doutrina; testes puros das regras
- [ ] Demos de captura da escolha de Doutrina, da tela de Especialização com as Doutrinas e do painel com a árvore de uma Arquearia de nível 8; lista de demos do `CLAUDE.md` atualizada
- [ ] GDD e glossário atualizados: Doutrina e Ápice saem da seção "Planejado" e a definição de Nível passa a citar os níveis 5 e 8
