# 06: Quatro Fusões novas

**What to build:** quatro Lendárias novas feitas com Ingredientes que já existem: Lanças do horizonte (Lançaria nv 3 + Estandarte), Bastilha (Torre nv 3 + Oficina), Cidadela (Alojamento nv 3 + Recrutamento) e Baluarte sagrado (Santuário + Égide + Retribuição). Traz também a regra de uma Lendária por Lote.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Reunir os Ingredientes de cada uma das quatro Fusões traz a Lendária como carta a mais na Mão seguinte, com as mesmas regras das Fusões antigas
- [ ] Lanças do horizonte: o golpe em linha atravessa a Onda inteira na direção do golpe
- [ ] Bastilha: a Torre atira ao mesmo tempo em todos os inimigos ao alcance
- [ ] Cidadela: as construções na área geram o Esquadrão em dobro, depois dos outros bônus de tropa e dentro do teto de tropas vivas
- [ ] Baluarte sagrado: o Escudo das tropas na Coluna não tem limite de tamanho
- [ ] Um Lote que já tem Lendária não é destacado nem aceita outra transformação, e o Ingrediente transformado continua contando pelo tipo original em outras Fusões: as funções puras já fazem isso, e este ticket cobre as duas regras com cenários no `Sim`
- [ ] O limite do Escudo, hoje global, passa a poder ser tirado por tropa, pela construção de origem dela estar na Coluna do Baluarte
- [ ] As dicas de Fusão (brilho roxo antes da descoberta, texto depois) valem para os Ingredientes das quatro
- [ ] As Lendárias novas têm o tom roxo e a fita com o nome no Tabuleiro, e a revelação com suspense na Mão
- [ ] O Perfil grava e lê as chaves das Fusões novas; uma chave desconhecida é ignorada
- [ ] Cenários no `Sim` para cada Fusão e para a regra de uma Lendária por Lote; testes atuais que fixam o total de 5 Fusões atualizados
- [ ] A demo `horde` confere o FPS com a Bastilha e as Lanças do horizonte contra 250 inimigos
- [ ] GDD atualizado com as quatro Fusões na tabela definitiva
