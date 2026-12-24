# 06: Marcos da Cura divina

**What to build:** a Cura divina deixa Escudo com 5 cópias, alcança o campo inteiro com 10 e traz de volta quem caiu com 20.

**Blocked by:** 04 (Marcos na tela e os da Chuva de flechas)

**Área de código:** cards, units, ui, bot, documentação

**Status:** done

- [x] Com 5 cópias, a cura que sobra vira Escudo mesmo sem a Égide, até metade da vida máxima, somado ao limite de cada Égide. Também vale para tropas com a vida cheia
- [x] Com 10, cura todas as tropas do campo e não pede alvo, no jogo e no bot
- [x] Com 20, as tropas que caíram na Batalha voltam no lugar em que caíram, com metade da vida
- [x] Cada tropa volta no máximo uma vez por Batalha por este marco e dentro do teto de tropas; soma com Cemitério, Legião dos Mártires e Segunda vida
- [x] Com Jejum ou Exaustão, ninguém volta. Na Onda Profana, a cura e o Escudo valem metade
- [x] Um cenário no `Sim` por marco, com 1 cópia a menos e com a cópia do marco, e um para a segunda Cura, que não traz a mesma tropa de novo
- [x] Os marcos aparecem na carta e no painel; GDD atualizado

## Notas para quem implementa

- Como a Cura de 20 cópias já alcança o campo todo, "quem caiu na área" quer dizer todos os que caíram.

## Notas da implementação

- **Escudo e campo inteiro**: `src/cards/powers/divine_heal.rs`. `heals_at(cast, ponto)` diz quem a Cura alcança; o efeito visual usa a mesma função. O limite extra do Escudo vale só para o uso da Cura: as outras curas seguem o limite da Égide.
- **Volta**: `src/cards/powers/casualties.rs`. `Casualties` anota as tropas de Esquadrão que caem, já sem ressurreições a gastar, com Lote, bônus, Força extra e vida máxima. No uso com 20 cópias, elas voltam na limpeza do mesmo passo, antes de a Batalha ser concluída.
  - Quem voltou leva `BroughtBack` e não é anotado de novo. A metade da vida é aplicada depois dos sistemas que equipam tropas novas, sobre a vida máxima de quando caiu, então a vida dobrada da Vanguarda também volta.
  - Sem vaga no teto, voltam primeiro os que caíram antes; os outros ficam para o próximo uso.
  - `TroopGround` passou a dizer qual tropa a Moenda levou, para ela não ser anotada.
- **Ordem nova**: as ressurreições do Cemitério agora rodam sempre antes de `conclude_battle`; antes, a ordem entre os dois não era definida.
- **Segunda morte**: a tropa que volta e cai de novo conta outra vez no Pacto de sangue e na Pensão.
- **Bot**: `heal_shot` espera metade das tropas vivas feridas, como antes, e não manda alvo com 10 cópias. Ele não olha quantas tropas caíram, então o marco de 20 fica medido por baixo.
- **Textos** mais curtos que os da spec ("Cura o campo, sem alvo", "Revive quem caiu"), porque os longos quebravam linha na carta e no painel.
- Conferido em captura com uma demo temporária, não guardada: carta e painel com 9 cópias, e uma Batalha com 20 cópias, antes e depois da volta.
