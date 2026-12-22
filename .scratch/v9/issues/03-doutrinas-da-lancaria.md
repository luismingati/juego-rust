# 03: Doutrinas da Lançaria

**What to build:** a Lançaria entra na árvore com as suas 6 Doutrinas e Ápices: Falange, Estocada, Nova carga, Impacto, Emboscada e Rastro (tabela na seção 11 do GDD). Este ticket traz os dois efeitos de controle novos, atordoamento e empurrão.

**Blocked by:** 01 (Doutrina e Ápice na Arquearia)

**Status:** done

- [x] A Lançaria de nível 5 com Especialização abre a escolha com as 2 Doutrinas dela, e o nível 8 dá o Ápice
- [x] Falange dá dano por lanceiro ao lado, até 2
- [x] Estocada empurra para leste os inimigos atingidos pelo golpe em linha, sem tirá-los do campo
- [x] Nova carga recarrega a Investida a cada abate; no Ápice, o golpe da carga causa dano quíntuplo
- [x] Impacto atordoa quem o golpe da carga atinge: o inimigo não anda nem ataca; um novo atordoamento renova o tempo, sem somar
- [x] O Chefe é imune a atordoamento e a empurrão; a escolta e os Reforços não são
- [x] Emboscada estende o dano dobrado dos Caçadores aos Sitiantes; Rastro dá dano até o fim da Batalha a cada Corredor abatido
- [x] Cada Ápice amplifica a Doutrina conforme a tabela; números na estrutura de balanceamento das Doutrinas
- [x] O inimigo atordoado tem uma marca visível
- [x] Um cenário no `Sim` por Doutrina, mais um para a imunidade do Chefe
- [x] GDD atualizado com as Doutrinas da Lançaria na seção definitiva

## Notas da implementação

- As 6 Doutrinas ficam em `board/lancery_doctrines.rs`, com os números em `BoardBalance.doctrines.lancery`. O controle é genérico e fica em `units/control.rs`: `Stunned { remaining }` e `Pushed { distance, rest }`, com `yields_to_control` decidindo quem cede (o Chefe e os aliados não).
- **Falange**: +15% (30%) por lanceiro aliado a até 1,25 tile, no máximo 2.
- **Estocada**: 0,5 tile para leste (1 tile no Ápice), a 8 tiles por segundo, presa à borda do campo. O alvo só pode ser empurrado de novo 1 s depois; sem isso um esquadrão seguraria um inimigo no lugar para sempre.
- **Nova carga** zera a recarga da Investida no abate; o quíntuplo do Ápice troca o fator da carga.
- **Impacto**: vale para todo inimigo que o golpe da carga atinge. `Stunned` tira o alvo dos sistemas de andar, atacar e curar; um novo atordoamento fica com o maior tempo restante.
- **Emboscada**: `RoleBane` passou de um papel com um fator para `{ runners, besiegers }`; a Torre de vigia e os Caçadores antigos têm os mesmos números de antes.
- **Rastro**: conta todo Corredor caído na Batalha, de qualquer autor, inclusive Corredores somados num inimigo só. Uma tropa que volta do Cemitério recomeça do zero.
- Marca do atordoamento: coroa de estrelas girando sobre o inimigo. Ela aparece na demo `doctrine-marks`, criada no ticket 05.
