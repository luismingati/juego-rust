# 09: Marcos do Vendaval

**What to build:** o Vendaval fere com 5 cópias, atordoa na entrada com 10 e leva até o Chefe com 20.

**Blocked by:** 04 (Marcos na tela e os da Chuva de flechas)

**Área de código:** cards, units, documentação

**Status:** done

- [x] Com 5 cópias, fere quem leva com o dano de uma Chuva de flechas de 1 cópia, vezes a força das cópias do Vendaval
- [x] Com 10, quem é levado à entrada fica atordoado por 2 s
- [x] Com 20, leva também o Chefe, que continua imune a atordoamento
- [x] As cópias do Vendaval seguem a mesma regra de usos dos outros Poderes
- [x] Da 6ª cópia em diante, cada uma soma 20% ao dano do Vendaval, e a carta mostra isso como nos outros Poderes
- [x] Um cenário no `Sim` por marco, com 1 cópia a menos e com a cópia do marco
- [x] Os marcos aparecem na carta e no painel; GDD atualizado

## Notas da implementação

- **Onde**: `src/cards/gale.rs`, agora com um `cast` chamado por `release`, como os outros Poderes; o plugin próprio saiu. Por uso, fere, tira os mortos e leva os outros. O atordoamento é o `CastField::stun` do ticket 08. `CastField` ganhou `damage`, que fere um inimigo só, e a `Grid`.
- **Vários usos no mesmo passo**: antes contavam como um só. Agora cada um fere e gasta o seu uso. Quem morre no primeiro não é ferido de novo e cai onde estava.
- **Chefe**: antes das 20 cópias, não é ferido nem levado, porque o dano vale para "quem ele leva".
- **Dano**: `gale_damage(cópias, golpe, balance)` devolve `None` antes da 5ª cópia. Por isso `force_label` passou a receber as cópias em vez da força. O painel mostra "Dano" a partir da 5ª.
- **Texto do marco de 10**: "Atordoa por 2 s". Com "na entrada" ele quebrava a linha na carta e na nota; o GDD diz onde.
- A carta continua dizendo "menos o Chefe", também com 20 cópias; o marco corrige na nota e na festa.
- Conferido em captura, com remendos temporários não guardados: `power-marks` com o Vendaval e uma Batalha com 10 cópias. A entrada fica fora da tela, então as estrelas do atordoamento não aparecem na câmera padrão.
- O marco do Chefe foi conferido só no `Sim`, não em captura. O balanceamento não foi medido.
