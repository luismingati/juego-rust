# 06: Fileira e Praça

**What to build:** três construções iguais seguidas na horizontal causam 40% a mais de dano, e quatro diferentes em quadrado ganham 40% a mais de vida. A Ficha diz de onde veio o bônus.

**Blocked by:** 01 (Leitura das Plantas)

**Bloqueio externo:** nenhum

**Área de código:** board

**Status:** ready-for-agent

- [ ] Fileira: +40% de dano nas construções dela; o Monastério ganha +40% de cura no lugar
- [ ] Praça: +40% de vida nas construções dela; a Torre ganha +40% de dano no lugar
- [ ] Mercado e Alojamento contam no desenho, mas não ganham nem mostram bônus
- [ ] Os dois entram na soma, junto da Forja e da Muralha, antes dos multiplicadores do Arsenal; a Grande obra não os aumenta
- [ ] Fileira e Praça se somam na mesma construção; duas Praças na mesma construção contam como uma
- [ ] O bônus lê o nível do tipo de Planta: +20 pontos por nível
- [ ] A Planta se forma ou se desfaz na hora, também para as Torres já de pé
- [ ] A Ficha mostra o bônus com "Fileira" ou "Praça" como origem, contorna os outros Lotes do desenho, e o total bate com o que a tropa recebe
- [ ] Cenários no `Sim`: três Quartéis em linha causam mais dano, e tirar o do meio (movendo) tira o bônus na Batalha seguinte; a Praça aumenta a vida das tropas e o dano da Torre; a Fileira de Monastérios cura mais; com nível 1, o bônus passa a 60%
- [ ] GDD: as regras gerais das Plantas e estas duas saem da seção 12 e vão para a do Tabuleiro; "Planta" sai de "Planejado" no glossário
