# Spec v10, etapa 9: acerto final dos números e da duração

**Status:** ready-for-agent

**Precisa de:** etapas 1 a 8.

## Problem Statement

Cada etapa foi medida sozinha, com números de primeira estimativa. Juntas, elas podem deixar a run fácil demais, longa demais ou com escolhas que ninguém faz.

## Solution

Medir a v10 inteira com o bot e com pessoas, ajustar os números do conteúdo novo e fechar a versão. Nenhuma regra nova entra aqui.

## User Stories

1. Como jogador, quero que a v10 seja tão difícil quanto a v9, para as novidades serem variedade e não facilidade.
2. Como jogador, quero chegar à Vitória em 15 a 25 minutos.
3. Como jogador, quero que nenhum Selo, Pacto ou Presságio seja a resposta certa sempre.
4. Como jogador, quero que nenhum seja sempre ruim.
5. Como jogador de Brasão alto, quero que o conteúdo novo não quebre a dificuldade mais alta.
6. Como jogador no Reinado, quero que ele ainda acabe um dia.
7. Como jogador, quero que a tela não trave com o exército no teto.
8. Como jogador, quero textos e nomes consistentes em todas as telas novas.
9. Como desenvolvedor, quero uma linha de base e um relatório final da v10, para a próxima versão comparar.
10. Como desenvolvedor, quero saber qual conteúdo causou cada desvio.
11. Como desenvolvedor, quero o GDD, o glossário e o `CLAUDE.md` descrevendo o jogo como ele está.

## Implementation Decisions

- **Primeiro medir, depois mexer.** A linha de base sai antes de qualquer ajuste, com 1.000 runs por política no Brasão 0, em `.scratch/v10/baseline.txt`.
- **Metas**, todas na tabela "Dificuldade" do GDD: aleatória entre 1% e 5%, gulosa entre 38% e 48%, poupadora entre 25% e 35%. No Reinado, no máximo 10% das runs vencedoras passam do dia 50, e nenhuma chega ao 100.
- **Presságios e Pactos**: 200 runs da gulosa com cada um forçado. Diferença acima de 15 pontos vira ajuste, para cima ou para baixo.
- **O que se ajusta, nesta ordem**: preço, chance e peso de sorteio do conteúdo novo; números dos efeitos novos; por último, as Ondas, começando pelas do Reinado. O conteúdo antigo não muda.
- **Sem teto novo** nas cartas que o [ADR 0002](../../../docs/adr/0002-multiplicadores-sem-teto.md) protege.
- **Duração**: três runs cronometradas por pessoas até a Vitória. Se a mediana passar de 25 min, sai a Audiência do dia 13; se ainda passar, a decisão volta para o Luis.
- **Desempenho**: a `horde` com 250 tropas, 50 convertidos e 250 inimigos, em release, numa máquina com placa de vídeo. Se ficar abaixo do que a v8 media (50 a 60 quadros por segundo), o teto de tropas desce, e a Força extra mantém o poder.
- **Fechamento**: relatório final em `.scratch/v10/relatorio-final.txt`, versão do jogo atualizada, seção 12 do GDD reduzida ao resumo de "Implementada", como a seção 11, e o glossário sem termos planejados.

## Testing Decisions

- A medição não vira teste automático: é um relatório, com as notas no ticket.
- Os testes existentes continuam passando depois de cada ajuste. Teste que fixa um número copiado do balanceamento passa a lê-lo de lá.
- Uma conferência repete a gulosa com outras 1.000 seeds, para separar ajuste de sorte.
- Uma medição por Brasão, do I ao V, com a gulosa confere que a vitória cai a cada um.
- **Prior art**: o ticket de balanceamento da v9 e os relatórios em `.scratch/v9/`.

## Out of Scope

- Regra, carta, tela ou inimigo novo.
- Mudar a dificuldade além da faixa da v9.

## Further Notes

- **Ordem sugerida**: linha de base; ajustes; Presságios e Pactos forçados; Brasões; runs cronometradas; FPS; textos e documentação.
- **Precisa de pessoas**: as runs cronometradas, o FPS e o que o bot não enxerga (Olhos vendados, regras alternativas das Casas e o prazer de jogar).
- **Decisões tomadas nesta spec, fora do grilling**: três runs cronometradas e a mediana delas; a medição por Brasão.
