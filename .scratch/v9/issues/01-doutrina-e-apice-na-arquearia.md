# 01: Doutrina e Ápice na Arquearia

**What to build:** a regra inteira da árvore com uma construção só. Pagar o nível 5 de uma Arquearia com Especialização abre a escolha de 1 entre 2 Doutrinas; o nível 8 dá o Ápice, que amplifica a Doutrina. A tela de Especialização passa a mostrar as Doutrinas de cada opção e o painel da construção desenha a árvore. Inclui as 6 Doutrinas da Arquearia: Brasa, Fornalha, Ricochete, Ponta pesada, Cabeça a prêmio e Abate limpo (tabela na seção 11 do GDD).

**Blocked by:** 00 (Ponto único de dano)

**Status:** done

- [x] Pagar o nível 5 de uma Arquearia com Especialização abre a escolha com as 2 Doutrinas daquela Especialização, na mesma tela da Especialização, e bloqueia a Batalha até a escolha
- [x] A Doutrina é a última da fila de escolhas do Planejamento; uma escolha fora da vez é recusada; a construção com Doutrina pendente recusa subir de nível
- [x] Os níveis 5 e 8 custam o preço normal do nível e dão o ×1,25 de sempre
- [x] No nível 8 a construção ganha o Ápice sem tela de escolha, com um aviso visível no Tabuleiro, e o efeito da Doutrina fica mais forte
- [x] O dano de fogo (Flechas de fogo, Torre incendiária e o Poder Incêndio) deixa o inimigo em chamas por alguns segundos, com um tom próprio; a marca não causa dano e não muda os números das cartas antigas; o Chefe também fica em chamas
- [x] As 6 Doutrinas da Arquearia e seus Ápices têm o efeito da tabela na Batalha, com os números numa estrutura de balanceamento própria
- [x] O Abate limpo não mata o Chefe; a Fornalha vale para tropas, Torres, Torreão, Poderes e explosões; Brasa e Ricochete respeitam o teto de reações em cadeia por quadro; morte por Exaustão não dispara Doutrina
- [x] A Doutrina entra na tela de escolha como mais uma origem de opções, ao lado das quatro que já existem
- [x] Os abates causados por Doutrina seguem a regra única de autoria
- [x] Cada Arquearia guarda a sua Doutrina; mover a construção não mexe nela; a Lendária escolhe Doutrina e mantém o efeito Lendário
- [x] Mercado, Alojamento e as construções ainda sem Doutrinas publicadas não abrem a escolha
- [x] A tela de Especialização lista, embaixo de cada opção, as 2 Doutrinas dela; a opção de Doutrina mostra também o texto do Ápice
- [x] O painel da construção desenha a árvore (Aprimoramento, Especialização, Doutrinas e Ápice), com o caminho percorrido aceso e o nível de cada marco; a Ficha mostra a Doutrina e o Ápice
- [x] Cenários no `Sim` para a escolha, o bloqueio, a ordem da fila, o Ápice e o efeito de cada Doutrina; testes puros das regras
- [x] Demos de captura da escolha de Doutrina, da tela de Especialização com as Doutrinas e do painel com a árvore de uma Arquearia de nível 8; lista de demos do `CLAUDE.md` atualizada
- [x] GDD e glossário atualizados: Doutrina e Ápice saem da seção "Planejado" e a definição de Nível passa a citar os níveis 5 e 8

## Notas da implementação

- **Regra** (`board/doctrines.rs`): `Construction.doctrine: Option<Doctrine>`; `doctrine_options(Specialization)` devolve as 2 Doutrinas ou `None` para Especialização sem Doutrina publicada, então publicar uma construção nova é acrescentar variantes e um braço ali. `DOCTRINE_LEVEL` = 5, `APEX_LEVEL` = 8, `Milestone { base, apex }` guarda cada número nas suas duas forças. `equip_doctrine` recebe `&Balance` e põe os componentes na tropa ou na Torre. Balanceamento em `BoardBalance.doctrines`, um grupo por construção.
- **Fila**: `PendingDecision::Doctrine` é a última; `raising.rs` recusa subir quem espera Doutrina (`AwaitsDoctrine`) e publica `ApexReached` no nível 8.
- **Em chamas** (`units/burning.rs`): `Burning` de 4 s, renovado a cada dano de fogo; tom laranja e chama pequena sobre o inimigo. O Chefe também recebe.
- **Marcas** (`board/exposure.rs`): `expose_enemies` escreve a `Vulnerability` única do alvo; o componente `Exposed` marca as que o sistema colocou. As Fornalhas de Arquearias diferentes somam entre si.
- **Brasa** dispara uma vez por Arquearia que a tem, pela fila de gatilhos de morte (respeita o teto por passo), com o dano da flecha de fogo daquela Arquearia. O abate é da Arquearia.
- **Ricochete** alcança 4 tiles e procura quem a flecha ainda não feriu; no Ápice os 3 saltos são um gatilho só no teto de reações.
- **Ponta pesada** é composta: ×1,2 por inimigo atravessado, contando o alvo (×1,4 no Ápice).
- **Cabeça a prêmio** triplica o ouro inteiro do abate, bônus das Flechas de caça incluído. **Abate limpo** confere a vida depois do golpe, não olha o Escudo e não mata o Chefe.
- **Telas**: `ChoiceOption.notes` lista as Doutrinas embaixo da Especialização e o Ápice embaixo da Doutrina; `PanelContent.tree` desenha a árvore (`board/path_tree.rs`). A faixa da construção fica vermelha no Ápice, com texto flutuante e brilho quando ele chega.
- **Testes**: `board/doctrine_drill.rs` (só em teste) tem os ajudantes dos cenários das próximas construções.
- Capturas conferidas: `doctrine`, `specialize-doctrines`, `doctrine-tree`.
