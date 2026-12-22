# 16: O Mestre de obras: dois níveis por uma demolição

**What to build:** o visitante mostra a construção que vai cair, e o jogador escolhe outra para subir 2 níveis.

**Blocked by:** 04 (Níveis de graça numa construção); 11 (Escolha do alvo, com o Esquadrão do Desertor)

**Bloqueio externo:** etapa 1, 03 (Demolir Melhorias e Lendárias); etapa 1, 14 (Fincada); etapa 1, 15 (Decreto Espólio das ruínas)

**Encaixe:** etapa 1: a Demolição, com o ponto único que demole um Lote sem devolver ouro e avisa as cartas que reagem, e o Selo Fincada, que impede a demolição

**Área de código:** board, cards (reações à Demolição), rounds, ui

**Status:** done

- [x] **Mestre de obras, Pacto 1**: uma construção à escolha sobe 2 níveis; outra, sorteada, é demolida sem devolução
- [x] A construção que cai é sorteada ao abrir e fica destacada no Tabuleiro, com o nome no Pacto, antes da resposta
- [x] O sorteio pula a Fincada e pode cair numa Lendária; ela não pode ser escolhida para subir
- [x] Só cabe com pelo menos duas construções, uma delas demolível, e outra que possa ganhar os 2 níveis inteiros; o Alojamento só serve no nível 1
- [x] Os níveis abrem as escolhas deles no lugar normal da fila, depois da Audiência
- [x] A queda conta como Demolição para Espólio das ruínas e Alicerces, pela mesma regra de já ter passado por uma Batalha
- [x] Cenários no `Sim`: ganho e custo juntos, sem ouro de volta; a Fincada nunca cai em muitas seeds; o Espólio das ruínas cresce; Lendária que cai não volta
- [x] Testes puros: quando o Pacto cabe, com uma construção, com todas Fincadas e com alvos no teto
- [ ] GDD: a oferta e a regra do Mestre de obras vão para a seção definitiva

## Notas

- O sorteio só considera quedas que ainda deixam outra construção capaz de ganhar os 2 níveis inteiros; assim a construção que cai nunca trava a escolha.
- A construção que cai continua contornada enquanto o jogador escolhe a que sobe.
- O GDD e o glossário entram na passada de documentos do fim da etapa.
