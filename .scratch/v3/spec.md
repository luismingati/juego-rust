# Spec v3: loop entre runs (Perfil, Conselho, Relíquias, Brasões e Casas)

**Status:** ready-for-agent

## Problem Statement

Hoje cada run começa do zero e termina numa tela de estatísticas com "Jogar de novo". Nada do que o jogador faz numa run pesa na seguinte: não há objetivo de longo prazo, não há motivo para tentar ir mais longe numa run perdida e o começo de toda run é idêntico. Falta o motivo para jogar "só mais uma".

## Solution

Um loop entre runs: **Conselho → Run → Tributo → Conselho**.

- O **Perfil** fica salvo em disco e guarda o que o jogador conquistou.
- No fim de toda run, o **Tributo** oferece 3 **Relíquias**; o jogador fica com uma. Desempenho melhor dá opções mais raras.
- Antes de cada run, no **Conselho**, o jogador escolhe a **Casa** (construção inicial e regra própria), o **Brasão** (dificuldade cumulativa) e equipa Relíquias nos **Espaços de Relíquia**.
- O poder ganho é limitado pelos Espaços e compensado pelos Brasões, para o jogo não ficar fácil nem virar grind.

## User Stories

1. Como jogador, quero que meu progresso entre runs fique salvo ao fechar o jogo, para continuar de onde parei.
2. Como jogador, quero ver o Conselho ao abrir o jogo, para decidir como vou jogar a próxima run.
3. Como jogador, quero um botão "Começar" no Conselho, para iniciar a run com as escolhas feitas.
4. Como jogador, quero que "Jogar de novo" me leve ao Conselho, para ajustar as escolhas antes da próxima run.
5. Como jogador, quero escolher 1 entre 3 Relíquias no fim de toda run, vencida ou perdida, para sentir que nenhuma run foi perdida à toa.
6. Como jogador, quero que um desempenho melhor aumente a chance de Relíquias raras e lendárias, para ter motivo de ir mais longe.
7. Como jogador, quero ver a raridade, o nome, a arte e o efeito de cada Relíquia oferecida, para escolher com clareza.
8. Como jogador, quero que o Tributo nunca ofereça uma Relíquia que já tenho, para que cada escolha acrescente algo.
9. Como jogador que já tem todas as Relíquias, quero que o Tributo seja pulado sem travar a tela de fim.
10. Como jogador, quero ver todas as Relíquias que conquistei no Conselho, para montar minha estratégia.
11. Como jogador, quero equipar Relíquias até o número de Espaços que tenho, para escolher quais valem para a run.
12. Como jogador, quero começar com 1 Espaço e ganhar mais com marcos (primeira vitória; primeira vitória no Brasão III), para sentir o perfil crescer.
13. Como jogador, quero que o efeito de cada Relíquia equipada valha desde o início da run, para que a escolha mude o começo do jogo.
14. Como jogador, quero algumas Relíquias de troca (ganha algo, perde algo), para ter escolhas interessantes, não só números maiores.
15. Como jogador, quero escolher o Brasão no Conselho, até o maior liberado, para regular o desafio.
16. Como jogador, quero que vencer no Brasão N libere o Brasão N+1, para ter uma escada de desafios.
17. Como jogador, quero ver no Conselho o que cada Brasão acrescenta, somado aos anteriores, para saber o que vou enfrentar.
18. Como jogador, quero que Brasões mais altos deem Relíquias mais raras no Tributo, para que o risco compense.
19. Como jogador, quero ver o Brasão da run no HUD e na tela de fim, para lembrar em que desafio estou.
20. Como jogador, quero escolher uma Casa no Conselho, para mudar a construção inicial e o estilo da run.
21. Como jogador, quero que cada Casa tenha uma regra própria visível no Conselho, para entender a diferença entre elas.
22. Como jogador, quero liberar Casas novas por marcos do Perfil, para ter novidades conforme jogo mais.
23. Como jogador, quero ver no Conselho como liberar uma Casa ainda bloqueada, para ter um objetivo.
24. Como jogador, quero que o Conselho lembre minhas últimas escolhas de Casa, Brasão e Relíquias, para não refazer tudo a cada run.
25. Como jogador, quero que um Perfil corrompido ou de versão antiga não quebre o jogo, para nunca perder a capacidade de jogar.
26. Como desenvolvedor, quero poder apontar o Perfil para outro arquivo por variável de ambiente, para testar sem mexer no meu progresso.
27. Como desenvolvedor, quero demos de captura do Conselho e do Tributo, para conferir a interface por imagem.

## Implementation Decisions

- **Novo assunto `meta`**, com `MetaPlugin` (lógica) e `MetaViewPlugin` (view), registrados no `game.rs`. Arquivos previstos: perfil, conselho, relíquias, tributo, brasões, casas e as views.
- **Perfil** é um `Resource` com: Relíquias conquistadas, Casas liberadas, maior Brasão vencido, contadores de marcos (runs jogadas, vitórias, maior rodada alcançada) e as últimas escolhas do Conselho.
  - Serialização própria em texto (linhas `chave=valor`, listas separadas por vírgula), sem dependência nova. `parse` e `serialize` são funções puras com testes de ida e volta; entrada inválida vira Perfil padrão ou ignora a linha ruim.
  - Arquivo: `JUEGO_PROFILE` se definida; senão `$HOME/Library/Application Support/juego/perfil.txt` (diretório de dados do sistema); falhando, `perfil.txt` no diretório atual.
  - Gravação e leitura em disco só acontecem no app real. O `Sim` usa Perfil em memória e nunca toca o disco.
- **Nova fase `RunPhase::Council`**. No cenário `NewRun`, o jogo abre no Conselho; "Começar" aplica as escolhas e roda o `RunSetup`. O `RestartRun` volta ao Conselho em vez de começar direto. Demos existentes continuam iniciando direto.
- **Escolhas da run** ficam num `Resource` (`RunLoadout`: Casa, Brasão, Relíquias equipadas), lido pelos sistemas do `RunSetup` e pelas regras. Sem Conselho (testes e demos), vale o padrão: Casa do Ferro, Brasão 0, sem Relíquias, que reproduz o jogo atual.
- **Relíquias**: catálogo com `RelicId`, raridade (Comum, Rara, Lendária), nome, descrição e arte. Efeitos aplicados no `RunSetup` ou como modificadores lidos pelos sistemas existentes (ouro inicial, vida do castelo, tamanho do Tabuleiro, tamanho da Mão, usos de Poder, Juros, tropas por Esquadrão, nível da construção inicial, Decreto inicial). Conjunto inicial sugerido (nomes e números ajustáveis no `Balance`):
  - Comuns: Cofre Antigo (+ouro inicial), Muralha Reforçada (+vida máxima do castelo), Mapa do Batedor (1ª troca de Mão grátis por rodada), Estandarte Velho (+vida das tropas), Moinho (+renda fixa).
  - Raras: Selo Real (começa com 1 Decreto aleatório), Terras Férteis (Tabuleiro começa 4×3), Relicário (+1 uso de cada Poder), Bolsa do Usurário (+teto de Juros), Pacto do Avarento (Juros dobrados, sem renda fixa).
  - Lendárias: Cálice Dourado (Mão de 4 cartas), Pedra Fundamental (construção inicial nível 2), Trombeta de Guerra (+1 tropa por Esquadrão).
- **Tributo**: função pura `tribute_offer(performance, owned, rng) -> Vec<RelicId>` com até 3 Relíquias distintas não possuídas. Desempenho = rodadas vencidas, vitória e Brasão; vira pesos de raridade (no `Balance`). Aparece na tela de fim (Vitória e Derrota) antes de "Jogar de novo"; a escolha entra no Perfil e é salva na hora.
- **Espaços**: função pura `relic_slots(profile)`: 1 + primeira vitória + primeira vitória no Brasão III (máximo 3).
- **Brasões**: 0 a V, cumulativos; função pura `crest_rules(level)` devolve os modificadores ativos. Sugestão: I inimigos +20% de vida; II castelo com −20% de vida máxima; III segundo ponto de entrada desde a rodada 1; IV Ondas +20% de orçamento; V trocar a Mão custa o dobro. Vencer no Brasão N grava N como maior vencido e libera N+1.
- **Casas**: catálogo com construção inicial, regra própria e condição de liberação (função pura sobre o Perfil). Sugestão:
  - Casa do Ferro (liberada): Quartel; guerreiros e lanceiros com mais vida.
  - Casa do Arco (chegar à rodada 8): Arquearia; arqueiros com mais alcance.
  - Casa da Moeda (vencer uma run): Quartel; Juros maiores, tropas com menos dano.
  - Casa da Fé (vencer no Brasão II): Monastério; monges curam mais e o castelo recupera vida no Espólio.
- **Interface**: Conselho em tela cheia com o kit de UI existente (painéis, fitas, botões, `CardArt`): colunas Casa, Brasão e Relíquias, e o botão "Começar". O Tributo usa cartas no estilo da Mão. HUD e tela de fim mostram Casa e Brasão.
- **Demos**: `JUEGO_DEMO=council` (Conselho com Perfil de exemplo) e `JUEGO_DEMO=tribute` (tela de fim com Tributo), ambas com Perfil em memória.

## Testing Decisions

- Bons testes observam comportamento externo: o que o Perfil guarda, o que o Tributo oferece, o que muda numa run com certa escolha. Não testam detalhes internos.
- Funções puras com testes unitários no próprio arquivo: `parse`/`serialize` do Perfil (ida e volta, linhas inválidas, versão desconhecida), `tribute_offer` (sem repetidas, sem possuídas, pesos de raridade por desempenho, menos de 3 disponíveis), `relic_slots`, `crest_rules` (cumulativo), liberação de Casas.
- Testes de integração no `Sim` (`src/core/sim.rs`), como os de rodadas e cartas: uma run com certa Relíquia, Casa ou Brasão começa com o efeito esperado; o fim da run grava o progresso no Perfil em memória; `RestartRun` volta ao Conselho.
- Exemplos existentes: `rounds/restart.rs`, `rounds/enemy_choice.rs`, `cards/decrees.rs` e `rounds/run_stats.rs`.
- Interface conferida por captura (`JUEGO_OFFSCREEN=1` com as demos novas).

## Out of Scope

- Moeda de meta, loja ou árvore de upgrades.
- Eventos entre rodadas, fusões de cartas, semente diária, PvP e modo infinito.
- Vários perfis, nuvem ou sincronização.
- Rebalanceamento geral do jogo além dos números das Relíquias, Brasões e Casas.
- Arte nova: tudo usa os assets do Tiny Swords.

## Further Notes

- Os nomes "Casa", "Brasão" e "Relíquia" foram escolhidos para não lembrar "reis" (9 Kings). O jogo é original.
- A pesquisa que embasou o modelo (Hades, Slay the Spire, Balatro, 9 Kings, Thronefall e outros) concluiu: variedade acima de poder bruto, poucos espaços equipáveis e dificuldade cumulativa opcional.
