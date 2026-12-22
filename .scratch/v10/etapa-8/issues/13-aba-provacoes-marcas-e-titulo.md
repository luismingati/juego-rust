# 13: Aba Provações, marcas e título

**What to build:** o Conselho ganha a aba Provações, entre Reino e Crônicas, conforme a versão C do protótipo: "Nenhuma" e as seis Provações, com a regra e a marca do maior Brasão. Quem venceu as seis ganha o título Coroa Inabalável.

**Blocked by:** 01: A run guarda Casa, regra e Provação; 03: Aba Reino com as Casas em cartões grandes

**Bloqueio externo:** nenhum

**Encaixe:** O lado direito, com os Presságios, está no ticket 16

**Área de código:** meta (telas do Conselho), debug (demos)

**Status:** done

- [x] A aba mostra "Nenhuma" e as seis Provações; cada uma com nome, regra e a marca "Brasão N" ou "Sem marca"
- [x] Clicar escolhe uma; o resumo ao lado de "Começar" muda em todas as abas, e a escolha fica ao trocar de aba
- [x] O Conselho continua abrindo na aba Reino, com "Nenhuma" escolhida
- [x] Antes da 1ª Vitória, a aba existe e mostra só "Fechadas" e "Vença uma run para abrir as Provações", sem nomes nem regras
- [x] Com as seis marcas, "Coroa Inabalável" aparece em dourado embaixo de "Conselho", em todas as abas, sem deslocar o resto
- [x] A escolha combina com qualquer Casa, regra, Brasão e Relíquia; quando uma Relíquia não serve à Provação, o motivo aparece nela
- [x] Enquanto os Presságios não existem, a lista ocupa a página sem deixar um painel vazio
- [x] Teste no `Sim`: escolher uma Provação, começar, vencer e voltar mostra a marca, e a Provação está em "Nenhuma"
- [x] Demos novas `council-trials` (com marcas e o título) e `council-trials-locked`, na lista do `CLAUDE.md`
- [ ] GDD ("Entre runs") e glossário (Conselho com três abas) atualizados

## Notas

- A marca ganha sem Brasão aparece como "Vencida sem Brasão", para não parecer falta de marca.
- A Relíquia que não serve (Selo Real na Sem lei; as de Juros na alternativa da Moeda) já fica apagada, com o motivo, e sai da run; o Perfil continua lembrando dela até a próxima troca de Relíquia. É a forma única que os tickets 05 e 09 pedem (`relic_conflict`).
