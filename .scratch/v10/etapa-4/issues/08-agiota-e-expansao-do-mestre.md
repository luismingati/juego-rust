# 08: Pactos de ouro: Agiota e expansão do Mestre de obras

**What to build:** os três Pactos que mexem em Juros, Obras e Tabuleiro sem pedir alvo.

**Blocked by:** 05 (A Audiência abre, com o Mercador)

**Bloqueio externo:** nenhum

**Área de código:** economy, buildings (Obras), board, rounds, ui (textos de Juros e Obras)

**Status:** done

- [x] **Agiota, Pacto 1**: recebe 150 de ouro e fica sem Juros por 3 rodadas, contando o Espólio do dia
- [x] **Agiota, Pacto 2**: entrega todo o ouro e ganha +10 no teto de Juros, para sempre. Pede pelo menos 50 guardados e não cabe com o Tesouro do Rei
- [x] O teto maior soma com Usura, Cofre real, Casa e Bolsa do Usurário, e o Pacto do Avarento continua multiplicando o resultado
- [x] A previsão de Juros da tela e o alvo de poupança do bot usam os valores com o Pacto
- [x] **Mestre de obras, Pacto 2**: "Expandir território" grátis, e a próxima Obra custa o dobro. Só cabe se o Tabuleiro ainda cresce
- [x] O preço em dobro aparece no painel das Obras, vale para qualquer Obra, inclusive as de segundo grau quando existirem, e acaba na primeira compra
- [x] Cenários no `Sim`: um por Pacto, com o fim do prazo do Agiota e a segunda Obra a preço normal
- [x] Testes puros: o Pacto 2 do Agiota com 49 e com 50 de ouro, e com o Tesouro do Rei; o do Mestre com o Tabuleiro no maior tamanho
- [x] Os efeitos novos ficam no registro da run
- [ ] GDD: as três ofertas vão para a tabela definitiva

## Notas

- O preço em dobro é aplicado sobre o preço final já arredondado, para ser sempre o dobro do que a tela mostrava.
- O GDD e o glossário entram na passada de documentos do fim da etapa.
