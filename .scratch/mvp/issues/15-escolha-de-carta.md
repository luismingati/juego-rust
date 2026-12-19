# 15: Escolha de carta: oferta, Desbloqueios e Dádivas

Spec: [MVP jogável](../spec.md)

**What to build:** Depois do resumo, aparece a Escolha de carta com 3 cartas diferentes: tipo pela cor, raridade pelo brilho, arte, nome, efeito e contexto. O jogador escolhe com clique ou teclas 1–3, troca a oferta (primeira troca da run grátis, preço crescente na mesma escolha, volta ao início na rodada seguinte) ou pula e ganha ouro. O gerador segue o GDD: rodadas 1–3 com uma Melhoria, um Desbloqueio e um Poder; depois no máximo 2 do mesmo tipo; raridade 65/30/5 (50/40/10 após elite) com contador de azar; filtro de cartas inúteis e pré-requisitos; peso ×2 para sinergias; Dádivas como reserva. Este ticket implementa os efeitos de Desbloqueio e Dádiva; Melhorias e Poderes aparecem na oferta como dados, mas seus efeitos vêm nos próximos tickets. O comando de debug de desbloqueio sai.

**Blocked by:** 11, 14

**Status:** ready-for-agent

Parcial: núcleo puro (catálogo, coleção, gerador de oferta, preços) feito em `cards.rs`; falta integração, tela e efeitos.

- [ ] Testes unitários: regra das rodadas 1–3, máximo de 2 por tipo, raridade com contador de azar, filtro, peso de sinergia, Dádiva de reserva, preço crescente da troca.
- [ ] Teste de simulação: com semente fixa, a oferta é reproduzível.
- [ ] Teste de simulação: escolher Arquearia libera a construção; o Desbloqueio não volta a ser oferecido.
- [ ] Teste de simulação: cada Dádiva aplica seu efeito (recursos, 2 peões acima do limite, vida do castelo).
- [ ] Teste de simulação: trocar a oferta cobra o preço certo; pular dá ouro.
- [ ] No jogo, a tela de cartas aparece após o resumo e a Preparação seguinte começa após a escolha.
