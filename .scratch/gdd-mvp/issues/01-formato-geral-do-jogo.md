# Formato geral do jogo

Type: grilling
Status: resolved

## Question

Qual é o destino deste mapa e qual o formato geral do jogo: estrutura da rodada, inimigo, persistência, vitória/derrota, tipos de carta, vocabulário e escopo do MVP?

## Answer

Resolvido em conversa com o usuário durante o mapeamento (Q1–Q16).

1. **Destino**: GDD da primeira versão jogável (MVP) de uma run completa, com um rei só.
2. **Rodada** = Preparação → Cerco → Escolha de carta. A Preparação é em tempo real com cronômetro (ordem de 60–90 s) e um botão para começar o Cerco antes.
3. **Cerco**: tropas lutam sozinhas com IA própria; o jogador pode dar ordens de movimento.
4. **Inimigo**: ondas PvE que ficam mais fortes a cada rodada, usando as outras cores do pacote. Sem rei rival com IA de RTS.
5. **Persistência**: base, construções e tropas sobreviventes continuam entre rodadas; perdas são permanentes.
6. **Vitória/derrota**: castelo com vida persistente; derrota quando chega a zero; vitória ao sobreviver ~15 rodadas, com chefe na última (run de 20–30 min).
7. **Cartas**: oferecer 3, escolher 1; mistura de Melhoria (passiva), Desbloqueio (prédio/tropa) e Poder (ativo, uso limitado).
8. **Vocabulário**: Run, Rodada, Onda, Carta (ver `GLOSSARY.md`); "turno" evitado. Glossário em pt-BR, código em inglês.
9. **"Ataque" renomeado para "Cerco"**, liberando "ataque" para o golpe de uma unidade.
10. **Recursos**: ouro, madeira e carne.
11. **Unidades**: Peão, Guerreiro, Arqueiro, Lanceiro e Monge. Peão e Guerreiro liberados no início; os demais podem vir por Desbloqueio.
12. **Construção livre** numa grade de tiles.
13. **Mapa fixo** desenhado à mão, igual em toda run.
14–16. Fora do escopo: progressão entre runs, som/música, salvar no meio da run.
