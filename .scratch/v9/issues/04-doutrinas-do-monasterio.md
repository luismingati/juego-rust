# 04: Doutrinas do Monastério

**What to build:** o Monastério entra na árvore com as suas 6 Doutrinas e Ápices: Purificação, Vigília, Fervor, Unção, Relíquia caída e Entrega (tabela na seção 11 do GDD).

**Blocked by:** 01 (Doutrina e Ápice na Arquearia)

**Status:** done

- [x] O Monastério de nível 5 com Especialização abre a escolha com as 2 Doutrinas dela, e o nível 8 dá o Ápice
- [x] Purificação fere os inimigos dentro da Cura em área pelo valor curado; os abates são do Monastério
- [x] Vigília dá cadência por um tempo à tropa curada; uma nova cura renova o tempo, sem somar
- [x] Fervor faz a Bênção aumentar também a cadência; Unção dobra o alcance da Bênção e, no Ápice, alcança todas as tropas
- [x] Relíquia caída deixa no chão, onde o monge morreu, uma relíquia que cura em volta pelo tempo do efeito, com marca visível
- [x] Entrega: abaixo do limiar de vida, o monge morre e cura por inteiro o aliado mais ferido; a morte conta como morte de monge para Mártires, Relicário, Pacto de sangue e Morte explosiva
- [x] As curas novas contam como cura: geram Escudo com a Égide, valem metade na Onda Profana e param na Exaustão
- [x] Cada Ápice amplifica a Doutrina conforme a tabela; números na estrutura de balanceamento das Doutrinas
- [x] Um cenário no `Sim` por Doutrina mostra o efeito na Batalha
- [x] GDD atualizado com as Doutrinas do Monastério na seção definitiva

## Notas da implementação

- As 6 Doutrinas ficam em `board/monastery_doctrines.rs`, com os números em `BoardBalance.doctrines.monastery`.
- **Purificação**: lê as mesmas mensagens `Healed` da Cura em área e fere pelo valor que uma tropa receberia (`TroopHealing::received`), então a Onda Profana corta os dois. O golpe é do monge, por isso o abate é do Monastério.
- **Vigília**: `Watched { cadence, remaining }` em quem recebeu a cura direta ou a em área; a cadência passa pelo `hastened` da Sede de sangue. Uma cura nova renova os 3 s.
- **Fervor**: +30% de cadência (o mesmo bônus de dano da Bênção), +60% no Ápice. Duas Bênçãos com Fervor não somam: vale a maior.
- **Unção**: o raio dobra; no Ápice é infinito.
- **Relíquia caída**: entidade no chão, com um lingote e o brilho da cura do monge, 2 tiles de raio e 6 de vida por segundo vezes a cura do nível. Soma com a cura na morte do Relicário.
- **Entrega**: o monge se sacrifica no fim do passo de Combate, antes da limpeza, então a morte segue o caminho normal (Mártires, Relicário, Pacto de sangue, Morte explosiva, Cemitério). Sem ferido por perto ou com a cura parada pela Exaustão, ele não se entrega. A cura inteira passa por `mend`: na Onda Profana o aliado recupera metade do que falta.
- A marca da relíquia aparece na demo `doctrine-marks`, criada no ticket 05.
