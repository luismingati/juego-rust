# Etapas da v10, bot e linha de base

Type: grilling
Status: resolved
Blocked by: 01, 02, 03, 04, 05, 06, 08, 09, 10, 11, 12, 13, 14, 15, 16, 18, 19, 20, 21

## Question

Já decidido em Presságios: as políticas gulosa e poupadora recusam o Presságio, e a aleatória sorteia. O bot joga sem Provação. Falta decidir como as políticas compram as Obras de segundo grau, que só existem no Reinado.

Em que etapas a v10 é implementada, em que ordem, e como o bot mede cada uma?

- As etapas, cada uma deixando o jogo jogável, pelos critérios das Notas do mapa. Abrir o código para estimar o esforço de cada sistema.
- O que cada política do bot faz com cada sistema novo, e o que o relatório passa a mostrar.
- A tolerância em torno da linha de base da v9, e quando ela é medida.
- As demos de `JUEGO_SCREENSHOT` de cada etapa.
- Onde ficam a spec e os tickets de cada etapa.
- A revisão final da seção 12 do GDD: nada contraditório entre os sistemas, seção 13 sem os Terrenos.

## Answer

As regras estão em "Bot", "Dificuldade" e "Etapas", na [seção 12 do GDD](../../../docs/GDD.md). Luis aceitou as sete recomendações:

1. **Nove etapas**, na ordem da tabela do GDD. A ordem saiu das dependências entre os sistemas; o esforço não foi estimado etapa a etapa.
2. **Bot simples**: joga o conteúdo novo como qualquer carta, não procura Plantas nem Terrenos e só compra as Obras de segundo grau depois das atuais.
3. **Opção de forçar** Presságio, Pacto ou Provação, para medir o que as políticas recusam.
4. **Margem** de uns 5 pontos em torno da v9 na gulosa e na poupadora, e de 1% a 5% na aleatória. Na v9, 3,3% (gulosa) e 5,7% (poupadora) das runs que venceram passam da rodada 50.
5. **Demos** com o caso mais cheio de cada tela, e o FPS da `horde` medido na máquina do Luis na etapa 1.
6. **Specs** em `.scratch/v10/etapa-N/`. A resposta era uma por vez; depois, Luis pediu todas de uma vez, e as nove foram escritas.
7. **Casa da Moeda sem Juros**: Usura e Banco real fora do sorteio, e as duas Relíquias de Juros apagadas.

Revisão da seção 12: a lacuna da resposta 7 foi a única encontrada antes das perguntas. Ao registrar, apareceu um resto dela para a spec da etapa 8: o Aprimoramento **Cofre real** do Mercado (+2 no teto de Juros) também não serve sem Juros. Sugestão, ainda sem resposta do Luis: aparecer apagado, com o motivo.
