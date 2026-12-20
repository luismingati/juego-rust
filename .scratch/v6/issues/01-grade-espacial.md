# 01: Grade espacial para buscar vizinhos

**What to build:** uma refatoração preparatória, sem mudar o comportamento do jogo. Hoje vários sistemas comparam cada unidade com todas as outras. Uma grade espacial reconstruída uma vez por passo passa a responder "quem está perto de mim" para a busca do inimigo mais próximo, a separação entre unidades e os golpes em área (varredura do lanceiro, explosões). Isso prepara a Batalha em escala da v6.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Recurso de grade espacial reconstruído uma vez por passo com as unidades vivas, consultável por raio, com testes no próprio arquivo (vizinhos dentro do raio, nada fora dele, células vizinhas, unidades na borda)
- [x] Busca do inimigo mais próximo, separação entre unidades e golpes em área passam a consultar a grade
- [x] Nenhum comportamento muda: todos os testes existentes continuam passando sem ajuste de expectativa

## Notas da implementação

- A grade fica em `src/units/spatial.rs`: o recurso `SpatialGrid` (células de 2 tiles) é reconstruído no começo de `GameSet::Ai` por `rebuild_spatial_grid`, com toda unidade que tem `Health`. `within(centro, raio)` devolve os vizinhos no raio na ordem de indexação, que é a mesma ordem das queries; assim os empates continuam iguais. Com raio infinito, a busca varre todos.
- Os sistemas que rodam depois do movimento (separação, torres, varredura do lanceiro, respingo das flechas, explosões e cura dos Mártires) usam `candidates`. Ela é o `within` com folga de `MAX_DRIFT` (1 tile), para cobrir o que as unidades andaram desde a reconstrução, e cada sistema confere a distância com a posição atual.
- Separação (`clash::resolve_bodies`): as funções puras `contacts`, `pushing_weights`, `spacing` e `body_moves` passam a receber os pares próximos, que `close_pairs` tira da grade, ordenados como no laço antigo. Com isso as somas de ponto flutuante dão os mesmos valores.
- Busca do inimigo mais próximo:
  - o `choose_target` dos inimigos usa a grade;
  - o `contact_target` e o `nearest_threat` dos aliados também;
  - o `think` dos aliados não monta mais a lista de inimigos por unidade e acha as posições por `HashMap`.
- Ficaram de fora as buscas da IA da v4 que o ticket 04 apaga (Linha de frente, Retaguarda, linha inimiga e escolha por ameaça sem raio), e também `board/` (respingo da Especialização e Chuva eterna) e o fogo dos Poderes.

