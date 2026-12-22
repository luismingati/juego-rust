# Spec v10, etapa 3: cartas de Facção e tela do Espólio

**Status:** ready-for-agent

**Precisa de:** etapa 1 (Selos, Demolição e teto de tropas) e etapa 2 (o Pátio dobra o Celeiro e a Moenda).

## Problem Statement

- **Escolher o inimigo é escolher um prêmio.** Vermelha, Amarela e Roxa mudam a luta de hoje, mas não a build.
- **A tela do Espólio não ajuda a decidir.** O relatório da Batalha disputa espaço com a escolha, que é o que importa ali.

## Solution

1. **Conjuntos de Facção**: vencer uma Facção pode trazer uma carta que só existe nela.
2. **Nova tela do Espólio**: a escolha do inimigo ocupa a tela, com uma carta grande por Facção, e o resultado do dia vira uma barra no topo.

As regras e as tabelas estão em "Cartas de Facção", "Teto de tropas vivas" e "Tela do Espólio", na seção 12 do `docs/GDD.md`.

## User Stories

### Conjuntos

1. Como jogador, quero que vencer uma Facção possa trazer uma carta dela, para escolher o inimigo pensando na build.
2. Como jogador, quero que mais Traços deem mais chance, para o risco pagar melhor.
3. Como jogador, quero ver a chance de cada opção antes de escolher.
4. Como jogador, quero que a carta venha no lugar de outra da Mão, sem tomar o lugar da Lendária nem da Rara garantida.
5. Como jogador, quero que uma carta já oferecida só volte depois das outras, para ver o conjunto inteiro.
6. Como jogador, quero ver apagadas as cartas que já saíram.
7. Como jogador, quero que Vazamento não dê carta, para vencer bem importar.
8. Como jogador, quero poder guardar a carta na Reserva.
9. Como jogador, quero que o conjunto só venha de vencer a Facção, para ele ser especial.

### Cartas

10. Como jogador, quero a Vira-casaca, para inimigos mortos lutarem do meu lado.
11. Como jogador, quero distinguir de relance um convertido de um inimigo.
12. Como jogador, quero a Milícia, para ter motivo de não subir nível.
13. Como jogador, quero o Décimo golpe, para muitas tropas fracas terem um pico.
14. Como jogador, quero a Pensão, para a build de Morte render ouro.
15. Como jogador, quero a Clareira, para deixar Lotes vazios ser um plano.
16. Como jogador, quero a Mesma lâmina, para concentrar tudo num Esquadrão render no exército inteiro.
17. Como jogador, quero o Celeiro, para um Esquadrão crescer a run inteira.
18. Como jogador, quero a Moenda, para trocar tropas por Torres cada vez mais fortes.
19. Como jogador, quero o Segundo amanhecer, para ganhar um dia antes do que me assusta.
20. Como jogador, quero ver quais dias o Segundo amanhecer empurra antes de jogá-lo.
21. Como jogador, quero o Vendaval, para salvar o castelo num aperto.
22. Como jogador, quero ver na Ficha quanto o Celeiro e a Moenda já acumularam.

### Tela do Espólio

23. Como jogador, quero comparar as três Facções em cartas grandes, com o efeito de cada carta do conjunto escrito.
24. Como jogador, quero escolher com um clique, como hoje.
25. Como jogador, quero o ouro total e a melhor construção numa barra no topo.
26. Como jogador, quero abrir uma gaveta com o relatório completo quando me interessar.
27. Como jogador, quero uma carta só, com "Continuar", no dia de inimigo fixo.

### Bot

28. Como desenvolvedor, quero no relatório a oferta, a compra e a vitória por carta de Facção.

## Implementation Decisions

### Entrega da carta

- O catálogo marca a Facção de cada carta. Cartas marcadas nunca entram no sorteio normal da Mão nem dos Decretos.
- A opção escolhida no Espólio já guarda a Facção e os Traços. A chance é decidida ao terminar a Batalha, com essa opção e o resultado dela.
- A carta entra na Mão já sorteada, trocando uma carta comum. Lendária e Rara garantida ficam fora da troca. Pode vir com Selo.
- O registro do que já saiu fica no estado da run, por Facção. O ciclo recomeça quando todas as cartas úteis tiverem saído.
- O peso de Arquétipo vale; Raridade e contador de azar, não.

### Efeitos

- **Convertido**: nasce depois do abate, no ponto único em que os abates já são creditados. Guarda o Lote que o converteu e tem limite próprio de 50 vivos. Não recebe Melhorias e não volta à vida.
- **Milícia, Clareira e Mesma lâmina** entram no cálculo de atributos do Esquadrão. A Mesma lâmina lê o maior dano depois das duas camadas, entre os Esquadrões com tropa viva, e os fatores de cada tropa vêm depois.
- **Décimo golpe** conta por Esquadrão, uma vez por golpe ou disparo, e zera a cada Batalha.
- **Pensão** paga numa linha própria do ouro do dia.
- **Celeiro**: a Área de influência ganha o formato Acima. O acumulado fica na carta, como na Arena, e some com a Demolição.
- **Moenda**: o sacrifício acontece no Grito e usa a morte aliada normal, com todas as reações.
- **Pátio** dobra o bônus do Celeiro e da Moenda, não o acúmulo.
- **Segundo amanhecer**: o calendário passa a ter um atraso, somado à run. Tudo o que depende da posição no calendário (tipo de Onda, orçamento, vida, Traços oferecidos, Chefe) lê a rodada menos o atraso. Juros, prêmios e recorde leem a rodada de verdade.
- **Vitória**: continua sendo derrubar o primeiro Chefe, então muda de dia sem regra nova.
- **Vendaval** reposiciona os inimigos na entrada sem causar dano nem disparar efeitos de empurrão.

### Tela e bot

- A versão C do [protótipo do Espólio](../prototipos/espolio.html) é a referência.
- O bot joga essas cartas como qualquer outra. A escolha da Facção continua sorteada.
- Demos novas: `faction-cards` (Espólio com conjuntos e uma carta já saída), `spoils-drawer`, `turncoats` (convertidos em Batalha) e `wide-spoils` (o caso com mais Traços e o texto mais longo). A `spoils` atual é atualizada.

## Testing Decisions

- **Um bom teste** verifica o que se vê no jogo ou o resultado de uma regra pura.
- **Cenários no `Sim`**:
  - vencer uma opção com dois Traços sempre traz uma carta daquela Facção na Mão seguinte; com Vazamento, nenhuma;
  - a carta não ocupa o lugar da Lendária nem da Rara garantida e some na troca de Mão;
  - o conjunto não repete antes de todas as cartas úteis saírem;
  - depois de 10 abates de um Esquadrão, o último inimigo volta como aliado; o Chefe, não;
  - com 50 convertidos vivos, a conversão seguinte se perde;
  - a Milícia para de valer no nível 2;
  - o décimo ataque do Esquadrão causa 5×, e a rajada conta um;
  - demolir um vizinho aumenta o bônus da Clareira;
  - quando o Esquadrão mais forte cai, a Mesma lâmina passa ao próximo;
  - o Celeiro cresce a cada 3 Ondas sem Vazamento e mantém o valor ao trocar de Lote;
  - a Moenda sacrifica no Grito, nunca a última tropa, e nada sem Torre;
  - jogar o Segundo amanhecer no dia 9 leva a elite ao dia 11 e o Chefe ao 16;
  - o Vendaval devolve os inimigos à entrada e deixa o Chefe.
- **Funções puras**: chance por Traços, ciclo do conjunto, calendário com atraso, formato Acima.
- **Prior art**: os testes da escolha do inimigo, da Rara garantida, do calendário, da Arena, da Crônica de guerra e da autoria do abate.
- **Desempenho**: a `horde` ganha 50 convertidos e é medida de novo.

## Out of Scope

- Conjunto da Facção Preta.
- Paz e Guerra do Embaixador (etapa 4), Embargo e Arca na carta do Espólio (etapa 5) e Olhos vendados (etapa 6). A tela só deixa lugar para eles.
- Dica de Fusão nas cartas de Facção (etapa 7).

## Further Notes

- **Ordem sugerida**: entrega da carta com Milícia e Pensão; tela do Espólio; Décimo golpe, Clareira e Mesma lâmina; Vira-casaca; Celeiro; Moenda; Vendaval; Segundo amanhecer; medição.
- **O mais arriscado**: Vira-casaca, porque um inimigo que vira aliado toca abate, autoria, limites e fim da Batalha; e Segundo amanhecer, porque muitos sistemas leem a rodada direto.
- **Medição e duração**: iguais às da etapa 1.
- **Decisão tomada nesta spec, fora do grilling**: a chance da carta é decidida no fim da Batalha, não no Planejamento.
