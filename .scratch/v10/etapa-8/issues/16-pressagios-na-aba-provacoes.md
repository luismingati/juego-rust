# 16: Presságios na aba Provações

**What to build:** o lado direito da aba Provações mostra os oito Presságios, só para consulta: a regra dos liberados e o que falta para liberar os outros.

**Blocked by:** 13: Aba Provações, marcas e título

**Bloqueio externo:** etapa 6, 02 (A tela da escolha, o sorteio e a liberação)

**Encaixe:** etapa 6: o catálogo dos oito Presságios, com nome, regra e a função pura que lê os liberados do Perfil

**Área de código:** meta (telas do Conselho), debug (demo)

**Status:** done

- [x] Os oito aparecem na ordem do catálogo, com a contagem de liberados sobre o total; o liberado mostra nome e regra
- [x] O bloqueado mostra o nome e o marco que o libera, sem a regra
- [x] Uma linha explica que a escolha é no dia 1; clicar num Presságio não faz nada
- [x] A lista lê o catálogo e a liberação da etapa 6, sem copiar textos nem condições
- [x] Antes da 1ª Vitória, os Presságios continuam visíveis ao lado do aviso de Provações fechadas
- [x] Cabe em 1280×720 com o texto mais longo, conforme a versão C do protótipo
- [x] Teste no `Sim`: um Perfil vazio mostra cinco liberados, e um com uma vitória mostra seis
- [x] Demos `council-trials` e `council-trials-locked` atualizadas; GDD: a parte dos Presságios no Conselho na seção definitiva

## Notas

A lista usa o catálogo e os marcos da etapa 6 (`Omen`), sem textos próprios. A contagem de liberados ocupa uma linha própria acima das cartas.
