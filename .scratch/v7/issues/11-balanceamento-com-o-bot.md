# 11: Balanceamento com o bot

**What to build:** ajustar os números do `Balance` com o relatório do bot, comparando com a linha de base do ticket 01, até as metas no Brasão 0:
- a política gulosa vence entre 40% e 60% das runs;
- a aleatória vence menos de 5%;
- as derrotas ficam entre as rodadas 6 e 15, e nenhuma rodada concentra mais de um terço delas;
- nenhuma carta tem taxa de escolha da gulosa abaixo de um quinto da média.

O que pode ser mexido: orçamento e crescimento das Ondas, vida dos inimigos, preços, renda, teto de Juros, números dos Traços, valores dos prêmios e números e tetos das 9 cartas novas. Regras não mudam neste ticket; se uma meta só fechar mudando regra, isso volta para discussão.

**Blocked by:** 02, 03, 05, 06, 08, 09, 10

**Status:** ready-for-agent

- [ ] Relatório de mil runs por política com tudo da v7 ligado, salvo ao lado da linha de base
- [ ] Comparação com a linha de base: curva de derrotas, ouro parado e cartas mortas, antes e depois
- [ ] Ajustes no `Balance` até as quatro metas, com o relatório final salvo em `.scratch/v7/`
- [ ] Conferência nos Brasões I a V: a vitória da gulosa cai a cada Brasão, sem chegar a zero no V
- [ ] Testes que fixam números alterados atualizados
- [ ] Notas no ticket: o que foi mudado, por quê, e as metas que não fecharam (se houver)
