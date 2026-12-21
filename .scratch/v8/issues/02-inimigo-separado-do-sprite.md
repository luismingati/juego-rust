# 02: Inimigo separado do sprite

**What to build:** cada inimigo da Onda aponta para uma aparência (folhas de sprite, tingimento e escala), e a view lê só a aparência. Hoje todas apontam para as unidades do pacote. Prepara os Chefes e, no futuro, classes novas de inimigos com arte própria. Nada muda na tela.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] O tipo de um inimigo e a aparência dele são dados separados
- [x] Trocar a aparência de um inimigo não exige mexer em regra de combate, IA ou Onda, e um teste mostra isso
- [x] Tingimento de Traço e clarão de golpe continuam funcionando por cima da aparência
- [x] Capturas das demos `battle`, `boss` e `traits` iguais às de antes
- [x] A prévia da Onda usa a mesma aparência

## Notas da implementação

- `src/units/appearance.rs`: `SheetSet` (folhas, tamanho do quadro e âncora), `Look` (folhas, tingimento e escala) e o componente `Appearance` (`Look` + cores da Facção). A view de unidades lê só `Appearance`; tropas do jogador também têm uma. `{faction}` no caminho da folha é trocado pela pasta da Facção, e arte própria simplesmente não usa o marcador.
- `src/rounds/enemy_looks.rs`: `EnemyLooks`, em `Balance.looks`, é o catálogo que liga cada inimigo à aparência. A Onda, a prévia e as opções do Espólio usam `EnemyLooks::appearance`.
- A escala saiu de `EnemyModifiers` (regra) e foi para o `Look` do chefe. Quem a aplica no `Transform` é a view, então no `Sim` a escala do `Transform` fica 1.
- O tingimento do Traço multiplica o da aparência, e o clarão devolve a cor que estava antes.
- Flecha e efeito de cura continuam saindo da Facção: são efeitos, não a aparência do inimigo.
- Teste de separação: a mesma Batalha (rodadas 10 e 15) com o catálogo trocado termina igual, segundo a segundo.
- Capturas, com 3 execuções de cada versão num target próprio: `traits` sai idêntica pixel a pixel nas execuções que caem no mesmo quadro. `battle` e `boss` já variam entre execuções da mesma versão (relógio e sorteio), então foram comparadas a olho: mesmas folhas, cores e tamanhos.
- A demo `battle` às vezes não termina com `JUEGO_OFFSCREEN=1`, também na versão anterior; não foi investigado aqui.
