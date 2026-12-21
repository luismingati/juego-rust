# 07: Traço permanente e Decreto do Chefe

**What to build:** depois de derrotar um Chefe e seguir reinando, o jogador escolhe 1 entre 2 Traços para valerem em todas as Ondas seguintes e depois 1 entre 3 Decretos grátis. É um peso e um ganho.

**Blocked by:** 03 (Vitória e Reinado)

**Status:** done

- [x] Depois do Espólio do Chefe vêm, nessa ordem, o Traço permanente, o Decreto e as escolhas de Aprimoramento e Especialização pendentes, e o Planejamento fica bloqueado até todas serem feitas
- [x] Encerrar na tela de Vitória não abre as escolhas
- [x] Os 2 Traços oferecidos são diferentes e nenhum já é permanente; com 3 permanentes a escolha não aparece mais
- [x] O Traço escolhido vale para toda a Onda seguinte, menos para o Chefe
- [x] O Espólio não oferece um Traço permanente, e uma Onda pode somar até 5
- [x] A opção sem Traço mostra "Só os permanentes" quando há algum, e o prêmio segue contando só os Traços da opção
- [x] Os permanentes ficam no topo da tela, com nome e regra ao passar o mouse; o tingimento mistura só os do Espólio
- [x] As opções não mudam se a tela for reaberta, e a run nova começa sem permanentes
- [x] As escolhas são visíveis ao `Sim`; demos de captura; GDD atualizado

## Notas da implementação

- Regras em `src/rounds/trait_choice.rs` (`TraitChoice`, `ChooseTrait { option }`, `trait_options`) e `src/rounds/traits.rs` (`PermanentTraits`, até 3). `WaveTraits` separa `drawn()` (Espólio) e `only_permanent()`; `iter`, `has` e `len` usam a união, e o tingimento, só os do Espólio.
- As opções de Traço e de Decreto são sorteadas ao entrar no Espólio do dia em que o Chefe caiu (`BossHistory::just_fell`) e abrem no Planejamento, como a escolha pós-elite. O Decreto é recusado enquanto o Traço espera.
- Ao escolher o Traço, a Onda já planejada é atualizada. Se ele coincidir com um Traço da opção de Facção já escolhida, não se repete; o prêmio não muda.
- Na prévia, os permanentes aparecem só como ícones: com 5 linhas o painel cobria os Poderes. O nome e a regra ficam no topo, ao passar o mouse.
- A carta de Espólio sem Traço, inclusive a de inimigo fixo, mostra "Só os permanentes".
- O bot ainda não responde à escolha de Traço, porque para na Vitória. O 13 precisa tratar `TraitChoice` antes de `DecreeChoice` em `settle_choices`.
- Demos: `trait-choice`, `permanent-traits` e `reign-spoils`.
