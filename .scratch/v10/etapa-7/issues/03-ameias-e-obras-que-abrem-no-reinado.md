# 03: Ameias e as Obras que abrem no Reinado

**What to build:** no Reinado, quem já comprou Muralhas reforçadas pode comprar Ameias quantas vezes quiser, e cada compra multiplica a vida das tropas por 1,1. Esta Obra traz a base das outras três: a condição de Reinado, a Obra que abre outra e o painel do Castelo em pares.

**Blocked by:** 01 (Multiplicadores de vida e de mais fontes)

**Bloqueio externo:** nenhum

**Área de código:** buildings, ui (painel de ações), board (Ficha)

**Status:** done

- [x] Uma Obra pode pedir o Reinado (primeiro Chefe já derrubado) e outra Obra comprada ao menos uma vez; a recusa é uma função pura e diz qual falta: "Abre no Reinado" antes da Vitória, e o nome da Obra que falta depois dela
- [x] Preço de 400, ×1,4 a cada compra, sem limite, na mesma conta das Obras atuais; o preço continua saindo de uma função só, onde o Pacto da próxima Obra em dobro (etapa 4) pode entrar
- [x] Ameias multiplica a vida das tropas que entram em campo por 1,1 por compra, na camada dos multiplicadores; não muda castelo, cura nem Escudo
- [x] O painel do Castelo mostra cada Obra de segundo grau ao lado da que a abre, apagada e com o motivo quando não pode ser comprada; com quatro pares, cabe inteiro na tela de 1280×720
- [x] Muralhas reforçadas continua à venda depois de abrir Ameias
- [x] A Ficha de uma construção de tropa mostra o multiplicador de vida de Ameias, com a origem "Ameias" e o total das compras
- [x] As compras são zeradas na run nova
- [x] Cenários no `Sim`: recusada antes da Vitória; recusada no Reinado sem Muralhas; duas compras multiplicam a vida das tropas por 1,21
- [x] A demo `works` mostra Ameias apagada; a demo nova `reign-works` mostra o painel no Reinado, com Ameias comprada
- [x] O bot aleatório já sorteia entre todas as Obras válidas: conferir que a condição nova vale também para ele
- [x] GDD: a regra de Obras de segundo grau e a linha de Ameias vão para "Obras do Castelo"; `CLAUDE.md` ganha a demo `reign-works` (vai no fechamento da etapa, num commit só de documentos)

## Notas

- Decisão do dono do projeto: Ameias não vale para as tropas convertidas (Vira-casaca), como as Melhorias.
- A Ficha soma as compras: "Multiplicador de vida ×1,21 Ameias ×2".
