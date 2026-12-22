# Spec v10, etapa 8: Maestria, Provações e tela do Conselho

**Status:** ready-for-agent

**Precisa de:** etapas 4, 5, 6 e 7, porque as Provações e as regras de Casa mexem em Pactos, Arca, Presságios e Obras.

## Problem Statement

- **Depois das Relíquias, falta motivo para trocar de Casa.** Quem achou a sua favorita não ganha nada jogando com as outras.
- **Falta um desafio diferente do Brasão.** Mais difícil hoje quer dizer só números maiores.
- **O Conselho está cheio.** Uma tela só não comporta regras de Casa, Provações e Presságios.

## Solution

1. **Maestria**: vencer com uma Casa libera uma regra alternativa e, depois, uma carta exclusiva dela.
2. **Provações**: seis regras adversas opcionais, com uma marca para cada uma vencida.
3. **Nova tela do Conselho**: abas Reino, Provações e Crônicas.

As regras estão em "Maestria de Casa", "Provações" e "Tela do Conselho", na seção 12 do `docs/GDD.md`.

## User Stories

### Maestria

1. Como jogador, quero ver quantas vitórias tenho com cada Casa e o que vem a seguir.
2. Como jogador, quero uma regra alternativa na 1ª vitória, para a mesma Casa jogar de outro jeito.
3. Como jogador, quero escolher entre as duas regras antes de cada run.
4. Como jogador, quero uma carta exclusiva na 3ª vitória, para ela aparecer nas runs daquela Casa.
5. Como jogador, quero que as vitórias valham em qualquer Brasão.
6. Como jogador, quero que nada disso me deixe mais forte de graça, só com mais opções.
7. Como jogador da Moeda sem Juros, quero que as cartas de Juros não apareçam, para não receber carta inútil.
8. Como jogador, quero saber na tela de Vitória o que acabei de liberar.

### Provações

9. Como jogador, quero escolher uma Provação depois da 1ª Vitória, para um desafio novo.
10. Como jogador, quero combiná-la com qualquer Casa, Brasão, Relíquia e Presságio.
11. Como jogador, quero a marca com o maior Brasão em que venci cada uma.
12. Como jogador, quero o título Coroa Inabalável ao vencer as seis.
13. Como jogador, quero ver a regra da Provação durante a run.
14. Como jogador com Peso do ouro, quero ver o limite de dano atual na Batalha.
15. Como jogador com Sem lei, quero que tudo o que daria Decreto dê outra coisa.
16. Como jogador com Inflação, quero ver o preço já aumentado nas cartas.
17. Como jogador com Mão única, quero ver quantas cartas ainda posso jogar no dia.
18. Como jogador com Terra arrasada, quero ver qual construção perdeu nível.
19. Como jogador com Reino de vidro, quero que as cartas que curam o castelo não apareçam.

### Conselho

20. Como jogador, quero as quatro Casas em cartões grandes, com as duas regras lado a lado.
21. Como jogador, quero um resumo da run ao lado de "Começar", em todas as abas.
22. Como jogador, quero que a Provação volte para "Nenhuma" ao abrir o Conselho, para não entrar numa sem querer.
23. Como jogador, quero consultar os Presságios e o que falta para liberar cada um.
24. Como jogador novo, quero ver que as Provações existem e como abri-las.
25. Como jogador com Perfil antigo, quero que ele abra sem perder nada.

### Bot

26. Como desenvolvedor, quero forçar uma Provação no bot, para saber se ela pode ser vencida.

## Implementation Decisions

### Perfil

- Ganha as vitórias por Casa e, para cada Provação vencida, o maior Brasão. As chaves são novas, a ausente vale zero e a versão do Perfil não muda.
- As vitórias por Casa começam do zero, mesmo com vitórias antigas.
- A vitória da Casa e a marca da Provação são gravadas quando o primeiro Chefe cai, no mesmo ponto em que a Vitória já é gravada.
- A Provação e a regra escolhidas valem para a run e não são lembradas no Perfil.

### Maestria

- A regra da run deixa de ser só a Casa e passa a ser Casa e regra. Os pontos que hoje consultam a Casa perguntam pela regra em vigor.
- **Ferro**: muda o preço das cartas daquelas construções antes do Selo.
- **Arco**: troca a construção inicial.
- **Moeda**: abates pagam em dobro e não há Juros. Usura e Banco real saem dos sorteios, os dois Pactos do Agiota deixam de caber e a Bolsa do Usurário e o Pacto do Avarento ficam apagados no Conselho, com o motivo. Relíquia já equipada sai da run.
- **Fé**: dá uma Égide que não conta como Decreto ativo nem pode ser copiada.
- As cartas exclusivas são marcadas no catálogo com a Casa e só entram no sorteio com ela em jogo e a 3ª vitória no Perfil.

### Provações

- Uma por run, junto da configuração da run. Cada uma age num ponto só:
  - **Peso do ouro**: limita o dano no ponto único de dano, lendo o ouro do momento. O limite vale antes das reações, que ficam de fora;
  - **Sem lei**: um filtro único diz que Decretos não podem sair, e cada lugar que os daria usa a troca escrita no GDD;
  - **Inflação**: soma o número de cartas já compradas ao preço, depois do Selo;
  - **Mão única**: conta as cartas jogadas no dia e recusa a terceira;
  - **Terra arrasada**: no Espólio, tira um nível da maior construção; as escolhas já feitas ficam;
  - **Reino de vidro**: metade da vida máxima, e o castelo recusa qualquer cura.
- **Terra arrasada** no empate de nível tira da mais antiga.
- As trocas de prêmio usam a mesma regra de prêmio possível do Espólio.

### Conselho

- A versão C do [protótipo do Conselho](../prototipos/conselho.html) é a referência.
- As abas viram Reino, Provações e Crônicas. O resumo da run e "Começar" ficam fora das abas.
- Antes da 1ª Vitória, a aba Provações mostra só como abri-las.
- As telas finais mostram a Provação, a marca nova e o que a Maestria liberou.

### Bot, capturas e documentação

- O bot joga com a regra original e sem Provação. A opção de forçar ganha as seis Provações.
- Demos novas: `council-kingdom`, `council-trials` (com marcas e o título), `council-trials-locked`, `trial-weight` (limite de dano na Batalha) e `mastery-unlock` (Vitória que libera uma regra). A `council` atual passa a abrir na aba Reino.
- Cada ticket move a sua parte do GDD e do glossário para a forma definitiva. O último tira da seção 12 tudo o que já foi implementado.

## Testing Decisions

- **Um bom teste** verifica o que se vê no jogo ou o resultado de uma regra pura.
- **Cenários no `Sim`**:
  - vencer com uma Casa soma só para ela e libera a regra no Conselho seguinte;
  - um cenário por regra alternativa mostra o efeito e a falta da original;
  - a carta exclusiva não aparece com outra Casa nem antes da 3ª vitória;
  - na Moeda sem Juros, o Espólio não paga Juros e Usura não aparece em cem Mãos;
  - com 30 de ouro no Peso do ouro, nenhum golpe passa de 30, e ganhar ouro sobe o limite;
  - com Sem lei, a elite dá uma Rara no lugar do Decreto, e nenhum Decreto aparece;
  - a Inflação encarece a segunda carta em 1;
  - a Mão única recusa a terceira carta, também da Reserva;
  - a Terra arrasada tira um nível e nunca passa do 1;
  - o Reino de vidro ignora a cura do castelo;
  - derrubar o Chefe grava a marca com o Brasão, e perder no Reinado depois não a apaga;
  - abrir o Conselho volta Provação e regra para o padrão.
- **Funções puras**: marcos da Maestria, leitura e escrita do Perfil com e sem as chaves novas, título, trocas de prêmio.
- **Prior art**: os testes de Casas, Relíquias, Brasões, Perfil e Conselho.

## Out of Scope

- Combinar Provações.
- Prêmio de força por Maestria ou Provação ([ADR 0003](../../../docs/adr/0003-progresso-entre-runs-so-variedade.md)).
- Desafio diário e seed fixa.

## Further Notes

- **Falta decidir**: na Casa da Moeda sem Juros, o Aprimoramento Cofre real do Mercado (+2 no teto de Juros) não faz nada. Proposta: aparecer apagado, com o motivo. Precisa da resposta do Luis antes do ticket dessa regra.
- **Ordem sugerida**: Perfil e nova tela com a aba Reino; regras alternativas; cartas exclusivas; Provações, em dois ou três tickets; aba Provações e título; opção de forçar; medição.
- **Medição**: a tabela "Dificuldade" do GDD, mais 200 runs da gulosa por Provação. As Provações não têm faixa: a que der zero vitórias é conferida por uma pessoa.
- **Limite da medição**: o bot não joga as regras alternativas, então elas precisam de runs de uma pessoa.
- **Decisões tomadas nesta spec, fora do grilling**: a ordem de preço Casa, Selo e Inflação; o desempate da Terra arrasada; as escolhas feitas ficam ao perder nível; a Égide da Fé não conta como Decreto ativo; a Relíquia de Juros já equipada sai da run.
