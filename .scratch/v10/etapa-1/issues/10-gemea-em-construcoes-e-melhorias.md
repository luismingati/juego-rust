# 10: Gêmea em construções e Melhorias

**What to build:** a construção ou Melhoria Gêmea custa 50% a mais e faz o efeito valer duas vezes: dois Esquadrões, duas flechas, renda em dobro, o dobro de alojados ou a Melhoria contada duas vezes.

**Blocked by:** 07 (Dourada na construção e na Melhoria)

**Bloqueio externo:** nenhum

**Área de código:** board (Esquadrões, Influência, Ficha), buildings (Torre), economy

**Status:** done

- [x] O preço é o normal mais 50%, arredondado para cima; o acréscimo é um número do `Balance`
- [x] A construção de tropa gera o dobro do Esquadrão no mesmo ponto da conta em que a Cidadela dobra; as duas juntas dão quatro Esquadrões, dentro do teto de tropas vivas em vigor
- [x] A Torre solta duas flechas por disparo em alvos diferentes, ou as duas no mesmo se só houver um. Vale com a Doutrina que atira em vários alvos, com o dobro de flechas, e com a Bastilha, com duas em cada inimigo
- [x] O Mercado rende em dobro o ouro do dia, com o Aprimoramento de renda; teto de Juros e ouro por abate não dobram
- [x] O Alojamento dá o dobro de tropas, com os Beliches
- [x] A Melhoria conta duas vezes na Área de influência, inclusive as que multiplicam, as que dão volta à vida e a Arena, sem contar em dobro os abates que ela guarda
- [x] O Espelho copia o efeito em dobro; um Espelho Gêmeo dobra o que copia, então quadruplica uma Gêmea
- [x] A Ficha mostra a Gêmea nas contas, com tropas, atributos e renda batendo com a Batalha
- [x] Subir o nível com uma Gêmea passa o Selo pelo preço maior; quando não passa, cobra o normal
- [x] Cenários no `Sim`: Esquadrão, Cidadela, Torre com um e com vários inimigos, Mercado, Alojamento, Forja, Arsenal, Cemitério e Espelho. A Gêmea entra no sorteio dessas cartas
- [x] GDD atualizado com essa parte da Gêmea

## Notas

- A Arena sob a Gêmea dá o dano em dobro, mas os abates guardados não dobram.
- As duas flechas da Torre vão primeiro para alvos diferentes.
- O GDD, o GLOSSARY e a frase da demo no CLAUDE.md entram no lote de documentação do fim da etapa.
