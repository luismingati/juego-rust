# Plano de execução da v10

144 tickets em nove etapas. O número é etapa/ticket. Um ticket entra assim que os seus bloqueios ficam prontos; as ondas abaixo são só a primeira chance de cada um, não uma barreira.

## Como executar

- Um branch de integração. Cada ticket roda com um agente próprio, numa cópia própria do repositório, e só entra na integração com `cargo fmt`, `cargo clippy --all-targets` e `cargo test` passando.
- Dentro de uma onda, começa primeiro o ticket que libera mais gente. É a ordem das listas.
- Dois tickets com a mesma "Área de código" podem andar juntos, mas o segundo a terminar junta o trabalho do primeiro antes de entregar. A linha "Encaixe" de cada ticket diz o que esperar.
- O GDD, o glossário e a lista de demos do `CLAUDE.md` mudam em quase todos os tickets. Conflito ali é só de texto: ficam as duas partes.
- O projeto pede Rust 1.97.1 (`cargo +1.97.1`).
- A medição grande da dificuldade é uma só, na etapa 9, com tudo pronto. Os tickets de medição das etapas 1 a 8 fazem uma conferência curta com o bot.

## Repetições resolvidas

- **Níveis de graça**: só 4/04. O 5/01 foi juntado a ele, e o número ficou vago.
- **Construção mais antiga**: só 5/02. Primogênitos e Terra arrasada a usam.
- **Opção de forçar do bot**: criada em 8/15. Presságio e Pacto só acrescentam os deles.
- **Preço e sorteio de cartas**: 8/02 vem depois da carta com Selo, porque os dois mexem nas mesmas funções.

## Ondas

### Onda 1 (19 tickets)

- [1/01 Carta com Selo opcional na Mão e na Reserva](etapa-1/issues/01-carta-com-selo-opcional.md): libera 67
- [4/01 Fila única de escolhas](etapa-4/issues/01-fila-de-escolhas.md): libera 50
- [1/02 Demolir uma construção pelo painel](etapa-1/issues/02-demolir-uma-construcao.md): libera 36
- [4/02 Registro de efeitos da run](etapa-4/issues/02-registro-de-efeitos-da-run.md): libera 33
- [2/01 Leitura das Plantas](etapa-2/issues/01-leitura-das-plantas.md): libera 32
- [8/01 A run guarda Casa, regra e Provação](etapa-8/issues/01-a-run-guarda-casa-regra-e-provacao.md): libera 32
- [1/04 Cantos fixos do Lote](etapa-1/issues/04-cantos-fixos-do-lote.md): libera 26
- [4/04 Níveis de graça numa construção](etapa-4/issues/04-niveis-de-graca.md): libera 25
- [3/03 A nova tela do Espólio](etapa-3/issues/03-tela-do-espolio.md): libera 22
- [2/02 Nível de luta separado do nível pago](etapa-2/issues/02-nivel-de-luta.md): libera 21
- [2/03 Terrenos sorteados e o Pasto](etapa-2/issues/03-terrenos-sorteados-e-pasto.md): libera 21
- [1/05 Teto de 250 tropas com Força extra](etapa-1/issues/05-teto-de-250-com-forca-extra.md): libera 20
- [5/03 Embargo anunciado, com Portões fechados](etapa-5/issues/03-embargo-anunciado-com-portoes-fechados.md): libera 20
- [7/01 Multiplicadores de vida e de mais fontes](etapa-7/issues/01-multiplicadores-de-mais-fontes.md): libera 20
- [7/02 Catálogo de Fusões pronto para crescer](etapa-7/issues/02-catalogo-de-fusoes-pronto-para-crescer.md): libera 20
- [3/02 A posição no calendário separada da rodada](etapa-3/issues/02-posicao-no-calendario.md): libera 19
- [5/02 A construção mais antiga](etapa-5/issues/02-antiguidade-das-construcoes.md): libera 19
- [7/14 Códice em 6 colunas](etapa-7/issues/14-codice-em-seis-colunas.md): libera 12
- [7/15 Chegada de cada Fusão no relatório do bot](etapa-7/issues/15-relatorio-do-bot-por-fusao.md): libera 10

### Onda 2 (27 tickets)

- [1/07 Dourada na construção e na Melhoria](etapa-1/issues/07-dourada-e-o-selo-no-tabuleiro.md): libera 38
- [3/01 Entrega da carta de Facção, com a Pensão](etapa-3/issues/01-entrega-da-carta-de-faccao-com-a-pensao.md): libera 38
- [4/05 A Audiência abre, com o Mercador](etapa-4/issues/05-audiencia-com-o-mercador.md): libera 31
- [1/03 Demolir Melhorias e Lendárias](etapa-1/issues/03-demolir-melhorias-e-lendarias.md): libera 24
- [6/01 O Presságio na fila e a primeira Mão que espera](etapa-6/issues/01-fila-e-primeira-mao.md): libera 24
- [2/06 Fileira e Praça](etapa-2/issues/06-fileira-e-praca.md): libera 23
- [4/03 A Onda do dia pode mudar no Planejamento](etapa-4/issues/03-mudar-a-onda-do-dia.md): libera 22
- [1/15 Decreto Espólio das ruínas](etapa-1/issues/15-espolio-das-ruinas.md): libera 21
- [2/07 Guarnição](etapa-2/issues/07-guarnicao.md): libera 20
- [2/09 Painel "Plantas do reino" e o contorno](etapa-2/issues/09-painel-plantas-do-reino.md): libera 19
- [2/05 Plantas e Terrenos nos cantos do Lote](etapa-2/issues/05-plantas-e-terrenos-nos-cantos-do-lote.md): libera 18
- [2/08 Pátio](etapa-2/issues/08-patio.md): libera 18
- [8/02 Preço e sorteio de cartas seguem as regras da run](etapa-8/issues/02-preco-e-sorteio-seguem-as-regras-da-run.md): libera 18
- [1/06 Aviso do teto e Força extra na Ficha](etapa-1/issues/06-forca-extra-na-tela.md): libera 17
- [2/04 Bosque e Veio de ouro](etapa-2/issues/04-bosque-e-veio-de-ouro.md): libera 17
- [5/08 Arca: níveis de graça depois do Decreto](etapa-5/issues/08-arca-regra-e-escolha.md): libera 17
- [2/14 Plantas e expansões no relatório do bot](etapa-2/issues/14-relatorio-do-bot.md): libera 16
- [7/03 Ameias e as Obras que abrem no Reinado](etapa-7/issues/03-ameias-e-obras-que-abrem-no-reinado.md): libera 15
- [8/15 O bot joga com uma Provação forçada](etapa-8/issues/15-bot-forca-uma-provacao.md): libera 15
- [5/05 Embargos Flanco fechado e Torres mudas](etapa-5/issues/05-flanco-fechado-e-torres-mudas.md): libera 14
- [5/07 Embargo Jejum](etapa-5/issues/07-embargo-jejum.md): libera 13
- [5/04 Embargo Silêncio](etapa-5/issues/04-embargo-silencio.md): libera 12
- [8/03 Aba Reino com as Casas em cartões grandes](etapa-8/issues/03-aba-reino-com-as-casas-em-cartoes.md): libera 11
- [8/11 Provação: Terra arrasada](etapa-8/issues/11-provacao-terra-arrasada.md): libera 11
- [8/04 Regras alternativas do Arco e da Fé](etapa-8/issues/04-regras-alternativas-do-arco-e-da-fe.md): libera 9
- [8/10 Provação: Peso do ouro](etapa-8/issues/10-provacao-peso-do-ouro.md): libera 9
- [8/14 A Provação na run e o que foi liberado nas telas finais](etapa-8/issues/14-provacao-na-run-e-nas-telas-finais.md): libera 9

### Onda 3 (47 tickets)

- [1/14 Fincada](etapa-1/issues/14-fincada.md)
- [1/10 Gêmea em construções e Melhorias](etapa-1/issues/10-gemea-em-construcoes-e-melhorias.md)
- [1/09 Selos em Decretos e Poderes](etapa-1/issues/09-selos-em-decretos-e-poderes.md)
- [3/05 Milícia e Clareira](etapa-3/issues/05-milicia-e-clareira.md)
- [3/10 Moenda](etapa-3/issues/10-moenda.md)
- [1/08 Selo na carta, no Lote e na Ficha](etapa-1/issues/08-selo-na-tela.md)
- [3/08 Vira-casaca e os convertidos](etapa-3/issues/08-vira-casaca.md)
- [4/11 Escolha do alvo, com o Esquadrão do Desertor](etapa-4/issues/11-escolha-do-alvo.md)
- [3/04 O conjunto da Facção na carta do Espólio](etapa-3/issues/04-conjunto-na-carta-do-espolio.md)
- [2/10 Prévia da Planta ao jogar e ao mover](etapa-2/issues/10-previa-ao-jogar-e-mover.md)
- [3/12 Segundo amanhecer](etapa-3/issues/12-segundo-amanhecer.md)
- [1/18 Selos no relatório do bot](etapa-1/issues/18-selos-no-relatorio-do-bot.md)
- [2/11 Traçado régio](etapa-2/issues/11-tracado-regio.md)
- [3/09 Celeiro](etapa-3/issues/09-celeiro.md)
- [3/06 Décimo golpe](etapa-3/issues/06-decimo-golpe.md)
- [3/07 Mesma lâmina](etapa-3/issues/07-mesma-lamina.md)
- [3/11 Vendaval](etapa-3/issues/11-vendaval.md)
- [3/15 O bot mede as cartas de Facção](etapa-3/issues/15-bot-e-cartas-de-faccao.md)
- [4/08 Pactos de ouro: Agiota e expansão do Mestre de obras](etapa-4/issues/08-agiota-e-expansao-do-mestre.md)
- [4/14 A Vidente](etapa-4/issues/14-vidente.md)
- [4/06 Quando a Audiência abre](etapa-4/issues/06-quando-a-audiencia-abre.md)
- [4/09 Pactos de tropas e Poderes: Ferreiro e Desertor](etapa-4/issues/09-ferreiro-e-desertor-nas-tropas.md)
- [4/10 Pactos de socorro: Abadessa e Decreto da Bruxa](etapa-4/issues/10-abadessa-e-decreto-da-bruxa.md)
- [4/07 Pactos em vigor na tela](etapa-4/issues/07-pactos-em-vigor.md)
- [5/06 Embargo Um de cada](etapa-5/issues/06-embargo-um-de-cada.md)
- [5/10 Embargo e Arca na carta do Espólio](etapa-5/issues/10-embargo-e-arca-no-espolio.md)
- [6/03 O Presságio no topo da tela e na tela final](etapa-6/issues/03-topo-da-tela-e-tela-final.md)
- [7/11 Irmandade de armas](etapa-7/issues/11-irmandade-de-armas.md)
- [5/09 A festa da Arca](etapa-5/issues/09-festa-da-arca.md)
- [5/11 Embargo e Arca no relatório do bot](etapa-5/issues/11-relatorio-do-bot.md)
- [6/02 A tela da escolha, o sorteio e a liberação](etapa-6/issues/02-tela-sorteio-e-liberacao.md)
- [6/06 Sem volta e a Mão de 7 cartas](etapa-6/issues/06-sem-volta.md)
- [6/07 Reino pequeno](etapa-6/issues/07-reino-pequeno.md)
- [6/08 Primogênitos](etapa-6/issues/08-primogenitos.md)
- [6/10 Tempestade](etapa-6/issues/10-tempestade.md)
- [6/11 Olhos vendados](etapa-6/issues/11-olhos-vendados.md)
- [7/05 Chancelaria](etapa-7/issues/05-chancelaria.md)
- [7/07 Forja das ruínas](etapa-7/issues/07-forja-das-ruinas.md)
- [8/09 Provação: Sem lei](etapa-8/issues/09-provacao-sem-lei.md)
- [6/09 Segunda vida](etapa-6/issues/09-segunda-vida.md)
- [6/13 Forçar um Presságio no bot](etapa-6/issues/13-forcar-pressagio-no-bot.md)
- [7/04 Armaria](etapa-7/issues/04-armaria.md)
- [8/05 Regras alternativas do Ferro e da Moeda](etapa-8/issues/05-regras-alternativas-do-ferro-e-da-moeda.md)
- [8/06 Cartas exclusivas: Muralha viva e Olho de águia](etapa-8/issues/06-carta-exclusiva-muralha-viva-e-olho-de-aguia.md)
- [8/12 Provação: Reino de vidro](etapa-8/issues/12-provacao-reino-de-vidro.md)
- [8/08 Provações: Inflação e Mão única](etapa-8/issues/08-provacoes-inflacao-e-mao-unica.md)
- [8/13 Aba Provações, marcas e título](etapa-8/issues/13-aba-provacoes-marcas-e-titulo.md)

### Onda 4 (22 tickets)

- [1/11 Gêmea em Decretos, Poderes, Dádivas e expansão](etapa-1/issues/11-gemea-nas-outras-cartas.md)
- [1/13 Efêmera](etapa-1/issues/13-efemera.md)
- [1/16 Decreto Alicerces e a marca no Lote](etapa-1/issues/16-alicerces.md)
- [1/12 Arrendada](etapa-1/issues/12-arrendada.md)
- [2/12 Demolição com Plantas e Terrenos](etapa-2/issues/12-demolicao-com-plantas-e-terrenos.md)
- [3/14 Celeiro e Moenda no Pátio](etapa-3/issues/14-celeiro-e-moenda-no-patio.md)
- [4/12 O Arauto](etapa-4/issues/12-arauto.md)
- [4/13 O Embaixador: Paz](etapa-4/issues/13-embaixador-paz.md)
- [4/15 Selos por Pacto: Bruxa e Ferreiro](etapa-4/issues/15-selos-da-bruxa-e-do-ferreiro.md)
- [4/16 O Mestre de obras: dois níveis por uma demolição](etapa-4/issues/16-mestre-de-obras-demolicao.md)
- [4/19 Audiência e Vidente no calendário atrasado](etapa-4/issues/19-audiencia-com-calendario-atrasado.md)
- [4/20 Bot com Pacto forçado e relatório](etapa-4/issues/20-bot-com-pacto-forcado.md)
- [7/08 Torre do ermo](etapa-7/issues/08-torre-do-ermo.md)
- [7/09 Renegados](etapa-7/issues/09-renegados.md)
- [5/12 Embargo e Arca com Segundo amanhecer, Demolição e Audiência](etapa-5/issues/12-encaixe-com-as-outras-etapas.md)
- [6/04 Maré e o fator de cadência das tropas](etapa-6/issues/04-mare.md)
- [7/10 Engenho de ossos](etapa-7/issues/10-engenho-de-ossos.md)
- [6/12 Os Presságios junto com Selos, Terrenos, Espólio novo e Pactos](etapa-6/issues/12-encaixe-com-as-outras-etapas.md)
- [7/06 Casa dos selos](etapa-7/issues/06-casa-dos-selos.md)
- [7/13 Contorno roxo na prévia da Fileira](etapa-7/issues/13-contorno-roxo-na-previa-da-fileira.md)
- [8/07 Cartas exclusivas: Mesada e Procissão](etapa-8/issues/07-carta-exclusiva-mesada-e-procissao.md)
- [8/16 Presságios na aba Provações](etapa-8/issues/16-pressagios-na-aba-provacoes.md)

### Onda 5 (11 tickets)

- [1/17 Dádiva Pira](etapa-1/issues/17-pira.md)
- [2/13 Selos com Plantas e Terrenos](etapa-2/issues/13-selos-com-plantas-e-terrenos.md)
- [3/13 Cartas de Facção com Selo e com Demolição](etapa-3/issues/13-faccao-com-selos-e-demolicao.md)
- [4/17 Marcas da Vidente no Tabuleiro](etapa-4/issues/17-marcas-da-vidente-no-tabuleiro.md)
- [4/18 O Embaixador: Guerra](etapa-4/issues/18-embaixador-guerra.md)
- [6/05 Febre do ouro](etapa-6/issues/05-febre-do-ouro.md)
- [7/17 As 17 Fusões juntas](etapa-7/issues/17-as-dezessete-fusoes-juntas.md)
- [7/12 Dica de Fusão no conjunto do Espólio](etapa-7/issues/12-dica-de-fusao-no-espolio.md)
- [7/16 Bot compra as Obras de segundo grau](etapa-7/issues/16-bot-compra-as-obras-novas.md)
- [8/17 Integração com Selos e cartas de Facção](etapa-8/issues/17-integracao-com-selos-e-cartas-de-faccao.md)
- [8/18 Integração com a Audiência](etapa-8/issues/18-integracao-com-a-audiencia.md)

### Onda 6 (2 tickets)

- [1/19 Medição da etapa 1](etapa-1/issues/19-medicao-da-etapa-1.md)
- [8/19 Integração com Embargo, Arca e Obras de segundo grau](etapa-8/issues/19-integracao-com-arca-embargo-e-obras-novas.md)

### Medições e fechamento, em fila

- [2/15 Medição da etapa 2](etapa-2/issues/15-medicao-da-etapa.md)
- [3/16 Medição da etapa 3](etapa-3/issues/16-medicao-da-etapa-3.md)
- [4/21 Medição da etapa](etapa-4/issues/21-medicao-da-etapa.md)
- [9/05 FPS da horde com o exército no teto](etapa-9/issues/05-fps-da-horde-no-teto.md)
- [5/13 Medição da etapa 5](etapa-5/issues/13-medicao-da-etapa-5.md)
- [6/14 Medição da etapa 6](etapa-6/issues/14-medicao-da-etapa.md)
- [7/18 Medição da etapa 7](etapa-7/issues/18-medicao-da-etapa-7.md)
- [8/20 Medição da etapa 8](etapa-8/issues/20-medicao-da-etapa-8.md)
- [9/01 Linha de base da v10 e origem de cada desvio](etapa-9/issues/01-linha-de-base-da-v10.md)
- [9/04 Textos e nomes consistentes nas telas novas](etapa-9/issues/04-textos-e-nomes-das-telas-novas.md)
- [9/02 Selos, Pactos e Presságios sem resposta certa](etapa-9/issues/02-selos-pactos-e-pressagios-sem-resposta-certa.md)
- [9/03 Dificuldade e Reinado na faixa da v9](etapa-9/issues/03-dificuldade-e-reinado-na-faixa.md)
- [9/06 Três runs cronometradas até a Vitória](etapa-9/issues/06-tres-runs-cronometradas.md)
- [9/07 O que o bot não enxerga](etapa-9/issues/07-o-que-o-bot-nao-enxerga.md)
- [9/08 Relatório final, outras seeds e Brasões I a V](etapa-9/issues/08-relatorio-final-e-brasoes.md)
- [9/09 Documentação e versão da v10](etapa-9/issues/09-documentacao-e-versao.md)

## Decisões dos agentes, confirmadas pelo Luis

Estão escritas nos tickets.

- **Etapa 1**: preço arredonda para cima e devolução para baixo; Poder repetido segue a regra de subir nível; Decreto ou Poder Efêmero que some não conta como Demolição; o Mercado Gêmeo dobra só a renda diária; a Bastilha Gêmea solta duas flechas por inimigo; a Força extra também multiplica a regeneração; a Pira Gêmea com um só alvo demole esse; a cobrança da Arrendada não reduz a Façanha.
- **Etapa 2**: a fração de ouro do Veio acumula por construção; o Pátio dobra o bônus da Arena, não os abates; a Grande obra não aumenta o Bosque; o botão "Plantas do reino" só aparece no Planejamento.
- **Etapa 3**: a Milícia é multiplicador, na segunda camada; se o décimo abate é o Chefe, a conversão se perde; o Espólio de inimigo fixo não avança sozinho com a gaveta aberta.
- **Etapa 4**: "por 3 rodadas" conta o dia da Audiência; o Pacto da Bruxa só cabe se o castelo sobreviver; o Poder do Desertor, com espaços cheios, só reforça um que o jogador já tem; o Mestre de obras aceita Alojamento só no nível 1; o primeiro Pacto do Arauto não aparece com Onda Miserável; só uma Facção em Paz por vez.
- **Etapa 5**: o Jejum vale também para os inimigos; o Torreão atira em Torres mudas; no Um de cada, a cura do Monastério repetido não cai, e Mercados e Alojamentos repetidos não o ativam; guardar na Reserva é livre em Portões fechados; o Alojamento de nível 3 não entra na Arca.
- **Etapa 6**: prêmio em dobro que não cabe vira ouro; Olhos vendados mantém a Força extra e os Traços permanentes à mostra; Primogênitos usa o nível pago; o quinto da Onda arredonda para cima.
- **Etapa 7**: Gêmea ou Pátio na Forja das ruínas faz o multiplicador entrar duas vezes; Ameias e Armaria não valem para os convertidos, como as Melhorias.
- **Etapa 8**: Muralha viva e Olho de águia são Raras de 60, Mesada e Procissão são Incomuns de 35; o Olho de águia chega a +50% de dano; a Mesada entra no preço entre o Selo e a Inflação; Sem lei apaga o Selo Real no Conselho; o Peso do ouro limita também a morte instantânea; a Égide da Fé não serve de Ingrediente; no Reino de vidro, Muralhas reforçadas só aumenta a vida máxima.
- **Etapa 9**: cada Selo também é medido em 200 runs forçadas; se o FPS cair, o teto desce de 50 em 50, até 100.

## Perguntas em aberto

- Se a mediana da duração ficar abaixo de 15 minutos, ou o FPS falhar com 100 tropas, a decisão volta para o Luis.
