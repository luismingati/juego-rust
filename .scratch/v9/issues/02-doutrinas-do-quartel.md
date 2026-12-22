# 02: Doutrinas do Quartel

**What to build:** o Quartel entra na árvore com as suas 6 Doutrinas e Ápices: Parede, Contragolpe, Sede, Último fôlego, Provocação e Juramento (tabela na seção 11 do GDD).

**Blocked by:** 01 (Doutrina e Ápice na Arquearia)

**Status:** done

- [x] O Quartel de nível 5 com Especialização abre a escolha com as 2 Doutrinas dela, e o nível 8 dá o Ápice
- [x] Parede e Contragolpe mexem no bloqueio dos Escudeiros: o bloqueio dobra com outro guerreiro ao lado; o dano bloqueado volta ao atacante
- [x] Sede recupera vida pelo dano causado e conta como cura (gera Escudo com a Égide, é cortada pela Onda Profana e para na Exaustão)
- [x] Último fôlego mantém o guerreiro lutando pelo tempo do efeito depois de chegar a zero; ele cai ao fim do tempo e não pode ser curado nesse intervalo
- [x] Provocação faz os inimigos no raio preferirem a Guarda; o Chefe e os Corredores mantêm o alvo deles
- [x] Juramento reduz o dano da Retaguarda enquanto houver um guarda daquele Quartel vivo
- [x] Cada Ápice amplifica a Doutrina conforme a tabela; números na estrutura de balanceamento das Doutrinas
- [x] A árvore no painel, a tela de Especialização e a Ficha mostram as Doutrinas do Quartel
- [x] Um cenário no `Sim` por Doutrina mostra o efeito na Batalha
- [x] GDD atualizado com as Doutrinas do Quartel na seção definitiva

## Notas da implementação

- As 6 Doutrinas ficam em `board/barracks_doctrines.rs`, um componente por Doutrina (`Rampart`, `Riposte`, `BloodDrinker`, `LastBreath`/`Gasping`, `Taunt`, `Oath`), com os números em `BoardBalance.doctrines.barracks`.
- **Parede**: troca o `DamageBlock` do guerreiro conforme haja outro guerreiro aliado a até 1,25 tile, de qualquer Quartel. Com 30% de bloqueio dá 60% e, no Ápice, 90%; o teto de 90% (`rampart_cap`) evita invulnerabilidade se o bloqueio base subir.
- **Contragolpe**: devolve o que o bloqueio tirou, pelo mesmo caminho da Retribuição dos Espinhos (`strike_back` em `board/legendaries.rs`); o abate é do Quartel.
- **Sede**: `combat.rs` publica `StrikeLanded { attacker, damage }` com a vida realmente tirada (sem o excesso do golpe fatal). A cura passa por `TroopHealing::mend`.
- **Último fôlego**: `hold_the_last_breath` roda na limpeza antes de quem devolve mortos e segura o guerreiro com `Gasping`; ao fim do tempo ele morre de verdade, com Cemitério, Morte explosiva e Pacto de sangue contando ali. Monges ignoram quem está nesse estado. Uma vez por vida.
- **Provocação**: entra em `units/ai.rs` antes da escolha normal de alvo e vale também para Sitiantes; Corredores e Chefe ficam de fora (`provokable`).
- **Juramento**: `shelter_the_rear` (`board/exposure.rs`) põe uma `Vulnerability` menor que 1 em arqueiros e monges enquanto houver guarda vivo daquele Lote; Quartéis diferentes multiplicam as reduções.
- A demo `levels` ganhou a Doutrina da fortaleza de nível 8, senão a tela de escolha pendente cobriria a captura.
