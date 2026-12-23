# 09: Selos em Decretos e Poderes

**What to build:** Decretos e Poderes também podem vir com Selo, começando pela Dourada, que rende 5 de ouro por Espólio. Os Decretos deixam de ser só uma contagem e passam a lembrar as cópias com Selo.

**Blocked by:** 07 (Dourada na construção e na Melhoria)

**Bloqueio externo:** nenhum

**Área de código:** cards (Decretos, Poderes, Cópia régia), economy, ui (Decretos e Poderes)

**Status:** done

- [x] A coleção de Decretos guarda a contagem de cópias e quais têm Selo. Cada cópia vale por si: duas Vanguardas, uma Dourada, rendem 5 de ouro
- [x] Quem lê a contagem de um Decreto continua recebendo o mesmo número de antes, sem mudar os efeitos
- [x] O espaço do Poder guarda o Selo. Repetir um Poder segue a regra de subir o nível: o Selo passa se o espaço não tem nenhum; senão, a carta vale como normal
- [x] Descartar um Poder encerra o Selo dele
- [x] A Cópia régia dá uma cópia sem Selo, e o Decreto grátis do Espólio também vem sem
- [x] A Dourada entra no sorteio para Decretos e Poderes
- [x] A lista de Decretos e o espaço do Poder mostram o Selo e a regra dele ao passar o mouse
- [x] Cenários no `Sim`: Decreto e Poder Dourados rendem; o descarte para a renda; a Cópia régia não rende; o Poder repetido segue a regra da passagem
- [x] GDD atualizado com a parte de Decretos e Poderes

## Notas

- Na lista de Decretos, um ponto da cor do Selo marca a cópia, e a regra aparece ao passar o mouse.
- O GDD, o GLOSSARY e a frase da demo no CLAUDE.md entram no lote de documentação do fim da etapa.
