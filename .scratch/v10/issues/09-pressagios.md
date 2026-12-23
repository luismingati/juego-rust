# Presságios

Type: grilling
Status: resolved
Blocked by: —

## Question

Quais são as regras dos Presságios, a escolha de 1 entre 3 no dia 1?

- O conjunto completo: os cinco do documento bastam para sortear 3, ou precisa de mais?
- Quais já vêm liberados e que marcos do Perfil liberam os outros, dentro do ADR 0003.
- A regra fechada de cada um: Febre do ouro (acúmulo de vários gatilhos), Maré (relógio e Exaustão), Primogênitos (mover, demolir e o teto de 80 tropas vivas), Sem volta (Relíquias e Obras que mexem na troca de Mão ou no tamanho da Mão) e Olhos vendados (anúncio do Chefe, Traços e Embargo; o que é "em dobro" para cada prêmio).
- Conflitos com Casa, Relíquia e Brasão que mexem na mesma coisa, e o que não deve ser oferecido.
- Como o bot escolhe sem distorcer a linha de base.

## Answer

As regras estão em "Presságios", na [seção 12 do GDD](../../../docs/GDD.md). As decisões e os motivos:

- **Oito Presságios**, os cinco do documento mais Segunda vida, Reino pequeno e Tempestade. Com cinco, 3 apareceriam em toda run e nada sobraria para o Perfil liberar.
- **Recusar** é permitido.
- **Febre do ouro** deixa de usar 30 de ouro fixos: os abates pagam uns 29 no dia 5 e quase 370 no 30. Um quinto da Onda dá uns 25 s por Batalha em qualquer dia.
- **Olhos vendados** não esconde o Embargo, que existe para o jogador se preparar.
- **Conflitos**: Sem volta com o Mapa do Batedor, e Reino pequeno com as Terras Férteis, não são oferecidos. Casas e Brasões não bloqueiam nenhum.
- **Liberação** por marcos que o Perfil já guarda: Vitórias, melhor dia e melhor Brasão vencido.
- **Bot**: a gulosa e a poupadora recusam, para manter a linha de base; a aleatória sorteia.
