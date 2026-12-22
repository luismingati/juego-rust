# 06: Quatro Fusões novas

**What to build:** quatro Lendárias novas feitas com Ingredientes que já existem: Lanças do horizonte (Lançaria nv 3 + Estandarte), Bastilha (Torre nv 3 + Oficina), Cidadela (Alojamento nv 3 + Recrutamento) e Baluarte sagrado (Santuário + Égide + Retribuição). Traz também a regra de uma Lendária por Lote.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Reunir os Ingredientes de cada uma das quatro Fusões traz a Lendária como carta a mais na Mão seguinte, com as mesmas regras das Fusões antigas
- [x] Lanças do horizonte: o golpe em linha atravessa a Onda inteira na direção do golpe
- [x] Bastilha: a Torre atira ao mesmo tempo em todos os inimigos ao alcance
- [x] Cidadela: as construções na área geram o Esquadrão em dobro, depois dos outros bônus de tropa e dentro do teto de tropas vivas
- [x] Baluarte sagrado: o Escudo das tropas na Coluna não tem limite de tamanho
- [x] Um Lote que já tem Lendária não é destacado nem aceita outra transformação, e o Ingrediente transformado continua contando pelo tipo original em outras Fusões: as funções puras já fazem isso, e este ticket cobre as duas regras com cenários no `Sim`
- [x] O limite do Escudo, hoje global, passa a poder ser tirado por tropa, pela construção de origem dela estar na Coluna do Baluarte
- [x] As dicas de Fusão (brilho roxo antes da descoberta, texto depois) valem para os Ingredientes das quatro
- [x] As Lendárias novas têm o tom roxo e a fita com o nome no Tabuleiro, e a revelação com suspense na Mão
- [x] O Perfil grava e lê as chaves das Fusões novas; uma chave desconhecida é ignorada
- [x] Cenários no `Sim` para cada Fusão e para a regra de uma Lendária por Lote; testes atuais que fixam o total de 5 Fusões atualizados
- [x] A demo `horde` confere o FPS com a Bastilha e as Lanças do horizonte contra 250 inimigos
- [x] GDD atualizado com as quatro Fusões na tabela definitiva

## Notas da implementação

- O catálogo cresceu nos lugares de sempre: `Fusion` (`HorizonSpears`, `Bastille`, `Citadel`, `HolyBulwark`, com `Fusion::COUNT = 9`), `RECIPES`, `CardId` (`COUNT = 49`), `CATALOG` e `CardPrices::of`. As chaves do Perfil são `horizon_spears`, `bastille`, `citadel` e `holy_bulwark`. Dica, revelação, tom roxo, fita e oferta como carta a mais não mudaram: já eram genéricas por receita e por Raridade.
- **Lanças do horizonte** (`board/legendaries.rs`): componente `HorizonSpear` na tropa e sistema `pierce_the_horizon`, que soma um `Strike` para cada inimigo na linha além do trecho que o golpe normal (ou as Lanças longas) já cobre. A regra pura é `horizon_victims`. O lanceiro continua precisando chegar ao alcance normal para golpear, e o golpe além do alcance só fere unidades, não construções, como as Lanças longas.
- **Bastilha**: componente `Barrage` e função pura `barrage_targets` em `buildings/tower.rs`; `fire_towers` solta uma flecha por inimigo ao alcance. Quem equipa é `equip_legendary_towers` (`board/legendaries.rs`), o gancho de Lendária para Torre que não existia. `equip_legendary` passou a tratar tropa e Torre.
- **Cidadela**: `citadel_squad` (`board/legendaries.rs`), chamada no fim de `mustered_squad`, depois da Trombeta de Guerra; o teto continua em `fielded_squads`. O fator é `LegendaryBalance::citadel_squads` (2). Na Ficha, a linha de Tropas mostra o total já dobrado e cita "Cidadela" no lugar de "Alojamento".
- **Baluarte sagrado**: `Shield` ganhou o campo `boundless`, e o limite passou a ser `shield_limit(health, shield, cap)`; `TroopHealing.shield_cap` continua sendo o limite global da Égide. `UpgradeBoost` ganhou `boundless_shield`, ligado por `UpgradeBoost::with_placed` no Santuário transformado, e `unbind_bulwark_shields` (`units/shield.rs`) marca o Escudo das tropas que nascem com ele. O Escudo que quebra ou a tropa que volta do Cemitério usa `Shield::emptied()`, que mantém a marca. O Baluarte mantém o +25% de dano do Santuário. Na Ficha, a linha do Escudo mostra "sem limite".
- `Board::transform` agora recusa o Lote que já tem Lendária (antes sobrescrevia; a proteção ficava só em `transformable_lots`).
- Nenhuma das 9 receitas divide o tipo transformado com outra, então o cenário de "uma Lendária por Lote" e de "o Ingrediente transformado continua contando" marca à mão uma Lançaria com outra Lendária: a receita das Lanças continua completa, a carta chega, é recusada nesse Lote e aceita numa segunda Lançaria madura.
- Os testes de cada efeito foram escritos junto do código, porque a primeira compilação levou mais de uma hora com outras sessões compilando na mesma máquina. Para conferir que eles falham sem a regra, os quatro efeitos foram desligados de uma vez e os 11 testes novos de efeito falharam.
- Demos: `legendary-board` mostra também as Lanças do horizonte, a Bastilha, a Cidadela e o Baluarte sagrado; `horde` põe a Bastilha e as Lanças do horizonte no Tabuleiro (`raise_horde_legendaries`), e o teste da horda no `Sim` usa o mesmo Tabuleiro.
- FPS da `horde`: uma execução offscreen em release deu 50,4 fps de média em 16,1 s de luta (809 quadros, pior quadro 166 ms), com a máquina carregada por outras compilações (carga média acima de 40). O registro da v8 é de 50,1 a 59,9. Ressalva: na demo a luta acontece na borda do alcance da Bastilha, então ela não chega a atirar nos 250 inimigos de uma vez, e só o Esquadrão da Lançaria (7 lanceiros) tem as Lanças do horizonte; os 100 lanceiros avulsos da horda não.

