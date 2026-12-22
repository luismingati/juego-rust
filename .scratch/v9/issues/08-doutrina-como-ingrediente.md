# 08: Doutrina como Ingrediente

**What to build:** uma Doutrina passa a contar como Ingrediente de Fusão, e a árvore da construção cruza com as Lendárias. Entrega Inferno (Arquearia com Fornalha + Incêndio) e Olho da tormenta (Torre com Aquecimento + Sede de sangue).

**Blocked by:** 01 (Doutrina e Ápice na Arquearia), 05 (Doutrinas da Torre), 07 (Poder como Ingrediente)

**Status:** done

- [x] O Ingrediente ganha o caso Doutrina, presente quando alguma construção do Tabuleiro tem aquela Doutrina, em qualquer nível a partir do 5
- [x] A Lendária transforma a construção que tem a Doutrina; só os Lotes com ela são destacados
- [x] Inferno: a marca de em chamas deixada por aquela Arquearia não apaga, e cada flecha a mais no mesmo inimigo aumenta o dano que ele recebe, sem teto
- [x] Olho da tormenta: o acúmulo do Aquecimento não se perde ao trocar de alvo
- [x] A dica de Fusão aparece na opção de Doutrina da tela de escolha: brilho roxo antes da descoberta, texto depois
- [x] A construção transformada mantém Nível, Especialização, Doutrina e Ápice
- [x] Cenários no `Sim` para as duas Fusões; testes puros de Ingrediente e de Lotes transformáveis com Doutrina
- [x] GDD atualizado: as duas Fusões na tabela e Doutrina na regra de Ingredientes; o total de Fusões chega a 12

## Notas da implementação

- `Ingredient::Doctrine(Doctrine)` é achado em `lot_holds` pela Doutrina da construção do Lote. `Ingredient::card()` virou `Option<CardId>`, porque a Doutrina não tem carta; `Ingredient::label()` escreve "Arquearia com Fornalha" no Códice, usando `doctrine_home`.
- **Inferno** (`Fusion::Inferno`): `Burning` com tempo infinito nos inimigos que as flechas daquela Arquearia queimam, e `InfernoBrand` conta as flechas no alvo direto. A primeira só marca; cada uma a mais dá +10%, sem teto. O aumento soma com a Fornalha dentro do fator de fogo e multiplica com o Alarme. `kindle` (`units/burning.rs`) nunca encurta uma marca, então outro fogo não apaga a do Inferno.
- **Olho da tormenta** (`Fusion::StormEye`): `StormEye` na Torre faz o Aquecimento seguir com o maior acúmulo em qualquer alvo. Ainda zera no começo e no fim da Batalha.
- **Dica**: `ChoiceOption.hint` mostra na tela de escolha o mesmo brilho e o mesmo texto da Mão; `FusionSight` junta o que a dica precisa saber. Vale só para a tela de Doutrina; a de Especialização, que lista as Doutrinas de cada opção, não mostra a dica.
- As duas Lendárias usam o preço das outras. Total de Fusões: 12; cartas: 55. O Códice de 12 espaços cabe na tela (captura `chronicles`); a captura `doctrine` mostra o brilho na Fornalha.
