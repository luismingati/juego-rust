# 13: Aba Provações, marcas e título

**What to build:** o Conselho ganha a aba Provações, entre Reino e Crônicas, conforme a versão C do protótipo: "Nenhuma" e as seis Provações, com a regra e a marca do maior Brasão. Quem venceu as seis ganha o título Coroa Inabalável.

**Blocked by:** 01: A run guarda Casa, regra e Provação; 03: Aba Reino com as Casas em cartões grandes

**Bloqueio externo:** nenhum

**Encaixe:** O lado direito, com os Presságios, está no ticket 16

**Área de código:** meta (telas do Conselho), debug (demos)

**Status:** ready-for-agent

- [ ] A aba mostra "Nenhuma" e as seis Provações; cada uma com nome, regra e a marca "Brasão N" ou "Sem marca"
- [ ] Clicar escolhe uma; o resumo ao lado de "Começar" muda em todas as abas, e a escolha fica ao trocar de aba
- [ ] O Conselho continua abrindo na aba Reino, com "Nenhuma" escolhida
- [ ] Antes da 1ª Vitória, a aba existe e mostra só "Fechadas" e "Vença uma run para abrir as Provações", sem nomes nem regras
- [ ] Com as seis marcas, "Coroa Inabalável" aparece em dourado embaixo de "Conselho", em todas as abas, sem deslocar o resto
- [ ] A escolha combina com qualquer Casa, regra, Brasão e Relíquia; quando uma Relíquia não serve à Provação, o motivo aparece nela
- [ ] Enquanto os Presságios não existem, a lista ocupa a página sem deixar um painel vazio
- [ ] Teste no `Sim`: escolher uma Provação, começar, vencer e voltar mostra a marca, e a Provação está em "Nenhuma"
- [ ] Demos novas `council-trials` (com marcas e o título) e `council-trials-locked`, na lista do `CLAUDE.md`
- [ ] GDD ("Entre runs") e glossário (Conselho com três abas) atualizados
