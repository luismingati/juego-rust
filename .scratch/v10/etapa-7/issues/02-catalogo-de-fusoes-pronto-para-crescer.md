# 02: Catálogo de Fusões pronto para crescer

**What to build:** prefactor, sem mudar o jogo. As cinco Lendárias novas vão ser feitas em paralelo, e hoje cada uma mexe em várias listas e num teste que fixa 12 Fusões. A receita, a carta e a chave do Perfil de cada Fusão passam a sair de uma definição só, e o total é contado a partir dela.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** cards, meta (Perfil)

**Status:** ready-for-agent

- [ ] Cada Fusão tem uma definição única com carta, Ingredientes, Ingrediente transformado e chave do Perfil; a lista completa e o total saem dela
- [ ] Os testes que fixam 12 passam a conferir a regra (uma carta, uma receita e uma chave própria por Fusão) sem número fixo
- [ ] A ordem do catálogo e as chaves gravadas não mudam: um Perfil atual é lido com as mesmas descobertas, e uma chave desconhecida é ignorada
- [ ] Um teste garante que nenhuma chave se repete e que toda receita tem ao menos um Ingrediente no Tabuleiro
- [ ] Os cenários atuais de Fusões, dicas e Códice passam sem mudança
