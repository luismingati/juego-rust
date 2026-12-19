# 05: Casas

**What to build:** no Conselho, o jogador escolhe a Casa. Cada Casa define a construção inicial do Tabuleiro e uma regra própria para a run (spec). A Casa do Ferro começa liberada; as outras se liberam por marcos do Perfil, e o Conselho mostra como liberar as bloqueadas. A Casa aparece no HUD e na tela de fim.

**Blocked by:** 01

**Status:** done

- [x] Catálogo das 4 Casas da spec, com construção inicial, regra e condição de liberação
- [x] Liberação como função pura sobre o Perfil, testada; Perfil grava as Casas liberadas ao fim da run
- [x] Regra e construção inicial de cada Casa aplicadas, cada uma com teste no `Sim`
- [x] Conselho mostra as Casas, bloqueadas com a condição; última Casa lembrada
- [x] Casa no HUD e na tela de fim
