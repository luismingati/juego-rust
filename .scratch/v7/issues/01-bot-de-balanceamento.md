# 01: Bot de balanceamento e linha de base

**What to build:** um comando à parte que joga runs inteiras no `Sim`, sem janela e sem disco, e imprime um relatório.
- Três políticas, cada uma uma função pura que recebe o estado visível do Planejamento e devolve a próxima jogada ou "Batalhar":
  - **aleatória**: qualquer jogada válida, ao acaso;
  - **gulosa**: compra a carta mais cara que cabe no ouro e posiciona no Lote que afeta (ou é afetado por) mais construções;
  - **poupadora**: igual à gulosa, mas só gasta o que passar do ouro necessário para o teto de Juros.
- Nas três, cada Poder é usado no Grito, no centro da massa inimiga, e a Facção, o Aprimoramento e a Especialização são escolhidos ao acaso.
- A mesma seed com a mesma política dá sempre a mesma run.
- O relatório mostra, por política: taxa de vitória, histograma da rodada de derrota, vida média do castelo por rodada, ouro guardado ao apertar "Batalhar" por rodada e taxa de escolha por carta (vezes jogada ÷ vezes oferecida).
- O relatório pode ser salvo num arquivo, e a linha de base (antes das outras mudanças da v7) fica guardada em `.scratch/v7/`.

**Blocked by:** v6 completa (o bot usa o Grito)

**Status:** ready-for-agent

- [ ] Estado visível do Planejamento (Mão, ouro, Tabuleiro, Decretos, prévia da Onda) num tipo que as políticas recebem
- [ ] Política aleatória, gulosa e poupadora em funções puras testadas com estados montados à mão
- [ ] Uso dos Poderes no Grito, no centro da massa inimiga, em função pura testada
- [ ] Condutor que joga uma run inteira no `Sim` com uma política e uma seed, incluindo as escolhas de Facção, Aprimoramento e Especialização
- [ ] Teste: a mesma seed com a mesma política dá o mesmo resultado; uma run com seed fixa termina em Vitória ou Derrota
- [ ] Coleta por run: resultado, rodada final, vida do castelo e ouro guardado por rodada, cartas oferecidas e jogadas
- [ ] Agregação em função pura testada e relatório em texto, com opção de salvar em arquivo
- [ ] `Sim` acessível fora da compilação de teste, sem entrar no binário do jogo
- [ ] Comando em `examples/`, separado do jogo e do `cargo test` (o `cargo run` continua abrindo o jogo), com número de runs, política e Brasão como argumentos; documentado no `CLAUDE.md`
- [ ] Linha de base de mil runs por política no Brasão 0 salva em `.scratch/v7/baseline.txt`
