# 02: Tela de escolha genérica com revelação

**What to build:** refatoração preparatória. A tela de Especialização vira uma tela de escolha genérica, que recebe título, rótulo da fita e 2 ou 3 opções quaisquer, e cujas opções desviram uma a uma com a mesma pose da revelação da Mão. Para o jogador, a Especialização continua igual, só que animada. A tela fica pronta para receber o Aprimoramento (05) e a 3ª Especialização (07).

**Blocked by:** 01 (Revelação da Mão)

**Status:** done

- [x] A tela aceita título, rótulo e uma lista de 2 ou 3 opções (nome, texto, arte), sem saber se é Aprimoramento ou Especialização
- [x] As opções desviram uma a uma a partir do instante em que a tela abre; opção virada não aceita clique
- [x] A Especialização atual passa a usar a tela genérica, com o mesmo comportamento (bloqueia a Batalha até escolher)
- [x] Testes atuais da tela de Especialização continuam passando ou são atualizados
- [x] A demo `specialize` continua funcionando, capturando com a revelação terminada

**Notas da implementação:**
- Tela genérica em `ui/choice_view.rs`: o recurso `PendingChoice(Option<ChoiceOffer>)` recebe `ChoiceOffer { ribbon, title, badge, hint, options: Vec<ChoiceOption { name, text, art }> }`; o clique numa opção desvirada emite a mensagem `ChoiceMade { option }` (índice), sem a tela saber o que está sendo escolhido. Os produtores rodam antes do set `ChoiceScreenSet`.
- `ChoiceReveal` guarda a oferta mostrada e o instante de abertura (`Time<Real>`); a pose vem de `reveal_pose` com `Flourish::Plain` por opção. A mesma oferta reaparecendo (Tabuleiro mudou) não recomeça a revelação; oferta diferente recomeça. `pose_transform` e `back_display` mudaram de `hand_view` para `hand_reveal` e são usados pelas duas telas.
- `ui/specialization_view.rs` virou produtor: `specialization_offer(phase, board)` monta a oferta e `picked_specialization` traduz o índice em `ChooseSpecialization`. O Aprimoramento (05) deve virar outro produtor que tem prioridade sobre este; o texto de aviso vem na oferta (`hint`), mas a dica da Mão ainda usa `SPECIALIZE_FIRST_HINT`.
- A demo `specialize` usa `ChoiceReveal::settled` e captura com a revelação terminada.
- Pendência do 01: passar o mouse numa carta da Mão ainda virada não destaca Lotes; `peeked_card` em `ui/hand_view.rs` só devolve a carta se ela estiver desvirada (testada).

