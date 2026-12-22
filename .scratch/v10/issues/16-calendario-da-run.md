# Calendário da run e fila de escolhas

Type: grilling
Status: resolved
Blocked by: 05, 06, 08, 09

## Question

O que acontece em cada dia da run, e em que ordem as escolhas aparecem?

- Uma tabela dos dias 1 a 15 e do ciclo do Reinado com Presságio, Audiência, Embargo e o anúncio dele, Arca, Decreto pós-elite, Vidente, elites, respiros e Chefe, com no máximo uma escolha grande nova por dia.
- O efeito da Vidente age no começo do dia 10, antes da elite, e pode abrir escolhas de nível.
- O lugar de cada escolha nova na fila atual: Traço permanente, Decreto, Aprimoramento, Especialização, Doutrina.
- O que se desloca quando o Segundo amanhecer mexe no calendário.
- Se a run até a Vitória ainda cabe em 15–25 min.

## Answer

As regras estão em "Calendário da run", "Audiência" e "Segundo amanhecer", na [seção 12 do GDD](../../../docs/GDD.md). Luis aceitou as seis recomendações:

1. **Tabela** dos dias 1 a 15 e ciclo de 5 dias no Reinado, com no máximo uma escolha grande nova por dia.
2. **Audiência e revanche**: ela espera o primeiro dia sem revanche nem recompensa de Chefe. Se o Chefe cai no 22, a Audiência do 23 vai para o 24.
3. **Ordem**: automático, Presságio, Audiência, Traço, Decreto, Arca, Aprimoramento, Especialização, Doutrina.
4. **Trava**: até a Arca, tudo; as escolhas de nível, só o "Batalhar".
5. **Segundo amanhecer**: o atraso dura até o fim da run. O código de hoje (`next_multiple_of` em `src/rounds/calendar.rs`) traria o Chefe seguinte no dia 20, então precisa mudar.
6. **Duração**: cabe, sem cortar nada.

### Medição

16 runs da gulosa e 16 da poupadora, Brasão 0, seeds 1 a 16, no jogo da v9. Tempo de jogo de cada Batalha, da Formação ao fim, equivalente a 1×.

- As médias por dia vão de 13 a 30 s, e a soma dos dias 1 a 15 dá 316 s (gulosa) e 323 s (poupadora). A mais longa durou 101 s.
- Sobram de 10 a 20 min para 15 Planejamentos e Espólios, de 40 a 80 s por dia.
- As seis escolhas grandes até o dia 15 somam uns 2 a 3 min por estimativa, sem medição: o bot não mede o tempo de uma pessoa.
- Os últimos dias têm poucas amostras (8 e 4 runs no dia 15), e o conteúdo da v10 pode mudar a duração das Batalhas.
