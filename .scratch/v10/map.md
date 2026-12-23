# Mapa v10: variedade

**Label:** wayfinder:map

## Destination

A seção 12 do `docs/GDD.md` com as regras fechadas de tudo o que entra na v10 (o plano atual mais todas as ideias de [Juego: ideias depois da v9](https://claude.ai/artifact/FPj669bXFsD3fJARBQZANR)), a ordem das etapas de implementação, e o `GLOSSARY.md` e os ADRs atualizados. As specs vêm depois, uma por etapa.

## Notes

- Só planejamento, em pt-BR. Nenhum código do jogo sai deste mapa; protótipos são descartáveis.
- Skills em toda sessão: `grilling` e `domain-modeling`. Nos tickets de protótipo, `prototype`.
- Tracker: markdown local. O tipo do ticket fica em `Type:`, a dependência em `Blocked by:` e o estado em `Status:` (`open`, `claimed`, `resolved`).
- Ao resolver um ticket, atualizar também a seção 12 do GDD e o glossário. Um termo novo passa antes pelas listas "Evitar" do `GLOSSARY.md`.
- **Uma v10 só**, sem v11 nem v12, dividida em quantas etapas forem precisas. Cada etapa deixa o jogo jogável, com testes e bot rodando. A coluna "Encaixe no plano da v10" do documento de ideias não vale mais: a Maestria fica na v10.
- **Todas as ideias entram**, com uma exceção já decidida, a Trégua. A regra de cada uma pode mudar bastante em relação ao documento, inclusive por causa de um protótipo.
- **Detalhe:** regras e casos de borda fechados. Os números são primeira estimativa, e o bot ajusta em cada etapa.
- **Plano atual da seção 12:** só reabre onde uma ideia nova encosta nele.
- **Critério de ordem:** dependência, depois o que mais muda as decisões dentro da run, depois esforço.
- **Dificuldade:** a taxa de vitória do bot no Brasão 0 fica perto da v9 (`.scratch/v9/relatorio-final.txt`: aleatória 3,2%, gulosa 42,8%, poupadora 29,8%). Ajusta-se primeiro o conteúdo novo e, se não bastar, as Ondas.
- **Duração:** a run até a Vitória continua em 15–25 min, com no máximo uma escolha grande nova por dia (Presságio, Audiência, Arca).
- **Primeira run:** tudo aparece, menos as Provações, que abrem na primeira Vitória, e parte dos Presságios, que o Perfil libera. A Maestria segue os marcos já decididos.
- Fatos do código: o teto de tropas vivas é 80 (`src/units/decree_effects.rs`; a v10 sobe para 250), as elites são só as rodadas 5 e 10 (`src/rounds/waves.rs`) e a fila de escolhas tem 5 tipos (`src/rounds/decisions.rs`).

## Decisions so far

- [Despojos de Facção](issues/01-despojos-de-faccao.md): viram **cartas de Facção**; eliminar a Onda escolhida traz uma na Mão seguinte com chance de 1/4, 1/2 ou certeza conforme os Traços, em rodízio e sem outro caminho.
- [Os cinco Selos](issues/02-os-cinco-selos.md): cada Selo só sai onde tem efeito; o que não passa vale como carta normal; a Fincada vale um nível a mais, a Arrendada cobra 5 por Espólio, e a Fusão torna a Efêmera permanente.
- [Demolição junto das ideias novas](issues/03-demolicao-e-as-ideias-novas.md): devolve metade do ouro pago de fato, nada tira a Fincada, e as cartas de Demolição só contam o que já passou por uma Batalha.
- [Os seis Decretos novos](issues/04-os-seis-decretos-novos.md): cópias somam; o convertido da Vira-casaca é tropa do Esquadrão que o converteu, a Milícia só vale no nível 1, e a Mesma lâmina dura enquanto o Esquadrão mais forte tiver alguém vivo.
- [Celeiro, Moenda, Segundo amanhecer e Vendaval](issues/05-celeiro-moenda-segundo-amanhecer-e-vendaval.md): o Celeiro afeta o Lote de cima, ele e a Moenda guardam o ganho na carta, o sacrifício é morte de verdade, e o Segundo amanhecer atrasa o calendário inteiro em um dia.
- [Audiência com dez visitantes](issues/06-audiencia-com-dez-visitantes.md): dias 3, 8 e 13 mantidos; a Vidente só vem na primeira, com 1 chance em 3; a Paz deixa duas opções no Espólio, a Guerra garante a carta, e o Ferreiro custa 150.
- [Leis de elite e Baú da elite](issues/08-leis-e-bau-da-elite.md): viram **Embargo** (seis proibições anunciadas antes) e **Arca** (+1 nível em 1, 3 ou 5 construções), nas elites e nos Chefes do Reinado.
- [Presságios](issues/09-pressagios.md): oito, com direito a recusar; cinco já liberados e três por marcos do Perfil; a Febre do ouro passa a medir um quinto do ouro da Onda.
- [Maestria e Provações no Conselho](issues/10-maestria-e-provacoes.md): seis Provações, uma por run, que não fixam nada e só dão uma marca com o maior Brasão; a Maestria fica como estava.
- [Protótipo das Plantas](issues/11-prototipo-das-plantas.md): as Plantas ficam, com 40% em Fileira e Praça, Guarnição de centro diferente e contorno só ao formar e ao tocar.
- [Regras das Plantas do reino](issues/12-regras-das-plantas-do-reino.md): Fileira, Praça, Guarnição e **Pátio**, visíveis desde o início; a mesma Planta não se soma, e a Dádiva **Traçado régio** sobe o nível de uma, sem teto.
- [Terrenos](issues/13-terrenos.md): dois por expansão, sorteados no começo da run e visíveis antes de comprar; o Veio de ouro paga em porcentagem para valer no Reinado.
- [Obras de segundo grau](issues/14-obras-de-segundo-grau.md): **Ameias**, **Armaria**, **Casa dos selos** e **Chancelaria**, só no Reinado e sem limite de compras, para o ouro parado virar exército.
- [Protótipo do Espólio](issues/15-prototipo-do-espolio.md): a versão C, com uma carta grande por Facção e o efeito de cada carta do conjunto escrito; ouro e relatório viram uma barra que abre uma gaveta.
- [Calendário da run](issues/16-calendario-da-run.md): no máximo uma escolha grande nova por dia, ordem fixa da fila, Audiência que espera a revanche acabar e atraso do Segundo amanhecer até o fim da run; as 15 Batalhas somam uns 5 min, então 15–25 min continua valendo.
- [Protótipo da tela do Conselho](issues/18-prototipo-da-tela-do-conselho.md): a versão C, com uma aba nova para Provações e Presságios, as Casas em cartões grandes e o título Coroa Inabalável.
- [Fusões com o conteúdo novo](issues/19-fusoes-com-o-conteudo-novo.md): cinco Lendárias novas (uma por Facção, uma da Demolição e uma das Plantas), a Planta formada vira Ingrediente, e o Espelho deixa de formar Pátio.
- [Teto de tropas vivas](issues/20-teto-de-tropas-vivas.md): sobe de 80 para 250, a sobra vira Força extra por Esquadrão em vez de se perder, e os convertidos ganham 50 vagas próprias.
- [Protótipo da informação no Tabuleiro](issues/21-prototipo-da-informacao-no-tabuleiro.md): a versão A, com um canto fixo do Lote para Selo, Terreno, Planta e marcas; na Batalha ficam só construção, nível e Terreno.
- [Etapas, bot e linha de base](issues/17-etapas-bot-e-linha-de-base.md): nove etapas com uma [spec cada](etapa-1/spec.md), bot simples com a opção de forçar o que ele recusa, e dificuldade perto da v9 medida no fim de cada etapa.

## Not yet specified

Nada: o mapa está completo, e as nove specs estão em `etapa-1/` a `etapa-9/`. A ordem dos tickets está no [plano de execução](plano.md).

## Out of scope

- **[Trégua](issues/07-tregua.md)**: cortada. No Reinado, o ouro do dia pulado não custa nada e o prêmio não atrai; no começo, só aumenta o buraco de quem já está mal.
- **Implementação:** começa depois deste mapa, pelas specs das nove etapas.
- **Desafio diário, PvP assíncrono, som e música, mais combinações de inimigos** (seção 13 do GDD): ficam para depois da v10. As Provações não precisam deixar nada pronto para o desafio diário.
- **A tabela "O que ficou de fora" do documento de ideias:** continua fora, pelos motivos escritos lá.
