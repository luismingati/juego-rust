# 12: O Arauto

**What to build:** uma aposta para o dia, com mais Traços e ouro em triplo, ou uma mudança para a run inteira, com um Traço permanente em troca de um Decreto.

**Blocked by:** 03 (A Onda do dia pode mudar no Planejamento); 11 (Escolha do alvo, com o Esquadrão do Desertor)

**Bloqueio externo:** nenhum

**Área de código:** rounds, cards (escolha de Decreto), ui

**Status:** done

- [x] **Pacto 1**: a Onda do dia ganha 2 Traços, sorteados e mostrados na oferta, e os abates dela pagam ouro em triplo
- [x] Os 2 Traços nunca incluem Miserável. O Pacto só cabe se os dois entrarem no limite de 5 e se a Onda não for Miserável
- [x] **Pacto 2**: o jogador escolhe 1 entre 2 Traços permanentes e depois 1 entre 3 Decretos, como passos de alvo da própria Audiência
- [x] Só cabe com menos de 3 Traços permanentes e com Traço livre para oferecer; os Decretos nunca são de Facção
- [x] O Traço permanente já vale na Onda do dia, como o do Chefe, e o teto de 5 é respeitado
- [x] As opções de Traço e de Decreto saem dos mesmos sorteios das escolhas atuais, sem mexer nas que estiverem na fila
- [x] Cenários no `Sim`: ouro em triplo com 2 Traços a mais e Onda normal no dia seguinte; Traço e Decreto escolhidos e ativos; voltar do Decreto ao Traço e ao Pacto sem efeito
- [x] Testes puros: quando cada Pacto cabe, com 0 a 3 permanentes e Ondas com 0 a 2 Traços
- [ ] GDD: as duas ofertas vão para a tabela definitiva

## Notas

- Os dois passos do Pacto 2 usam os mesmos sorteios das escolhas de Traço permanente e de Decreto, feitos ao abrir a Audiência.
- O GDD e o glossário entram na passada de documentos do fim da etapa.
