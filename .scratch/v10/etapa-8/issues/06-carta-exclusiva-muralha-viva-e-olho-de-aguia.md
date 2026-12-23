# 06: Cartas exclusivas: Muralha viva e Olho de águia

**What to build:** a 3ª vitória com uma Casa libera a carta exclusiva dela, que entra no sorteio só nas runs daquela Casa. Este ticket cria a marca de Casa no catálogo e as duas cartas de combate: Muralha viva (Ferro) e Olho de águia (Arco).

**Blocked by:** 01: A run guarda Casa, regra e Provação; 02: Preço e sorteio de cartas seguem as regras da run

**Bloqueio externo:** nenhum

**Área de código:** cards (catálogo e sorteio), units (vida e flechas), board (Ficha)

**Status:** done

- [x] O catálogo marca a Casa de uma carta exclusiva; ela só entra no sorteio com essa Casa jogada, em qualquer uma das duas regras, e a 3ª vitória já no Perfil ao começar a run
- [x] A 3ª vitória ganha durante a run não põe a carta no Reinado dela, só na run seguinte
- [x] A carta entra nos sorteios normais: Mão, troca de Mão, Rara garantida, Decreto de prêmio e as 3 opções pós-elite
- [x] Muralha viva: guerreiros e lanceiros nascem com mais vida, igual a 10% da vida máxima do castelo; arqueiros e monges não
- [x] Olho de águia: a flecha dos arqueiros causa mais dano quanto mais longe está o alvo, por uma função pura de distância, sem bônus de perto
- [x] Cópias somam, e a Cópia régia pode copiá-las
- [x] Preço, Raridade e números ficam no `Balance` e no catálogo. Primeira estimativa: Raras de 60; Olho de águia chega a +50% no alcance máximo do arqueiro
- [x] Cenários no `Sim`: cada carta tem o efeito; ela não aparece em cem Mãos com outra Casa nem com 2 vitórias, e aparece com 3
- [x] A Ficha mostra o bônus, com a origem
- [x] GDD: tabela de cartas e a regra das exclusivas; glossário: "carta exclusiva" como termo da Maestria

## Notas

- A abertura fica em `RunLoadout.exclusive_card`, marcada no `RunSetup` pelas vitórias que o Perfil já tem.
- A vida da Muralha viva entra depois dos multiplicadores, para somar 10% exatos por cópia.
- O bônus do Olho de águia cresce em linha reta até o alcance do próprio arqueiro.
- As exclusivas não têm Arquétipo.
