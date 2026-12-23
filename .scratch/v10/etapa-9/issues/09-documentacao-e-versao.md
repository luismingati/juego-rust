# 09: Documentação e versão da v10

**What to build:** fechar a v10: quem abre o GDD, o glossário ou o `CLAUDE.md` lê o jogo como ele está, sem nada "planejado".

**Blocked by:** 08 (Relatório final, outras seeds e Brasões I a V)

**Bloqueio externo:** nenhum

**Área de código:** nenhuma; só documentação e a versão do jogo.

**Status:** done

- [x] A seção 12 do GDD vira um resumo de "Implementada", como a seção 11, dizendo em que seções as regras estão
- [x] Nada se perde nessa redução: cada regra que ainda estiver na seção 12 (calendário, duração, dificuldade, o que sobrar) vai para a seção do seu assunto, e o que é do bot vai para o `CLAUDE.md`
- [x] Os números do GDD são os do balanceamento final, inclusive o teto de tropas e os dias de Audiência
- [x] O `GLOSSARY.md` não tem mais a parte "Planejado para a v10": cada termo fica junto do seu assunto, definido como foi implementado
- [x] O `CLAUDE.md` descreve os argumentos novos do bot, o que o relatório passou a mostrar, as demos novas, e aponta `.scratch/v10/baseline.txt` e `.scratch/v10/relatorio-final.txt`
- [x] Os trechos do `CLAUDE.md` que a v10 mudou estão certos: tropas da `horde`, abas do Conselho e a demo `council`
- [x] Os links da documentação para seções do GDD e para os ADRs funcionam
- [x] A versão do jogo sobe de 0.6 para 0.7.0, no `Cargo.toml` e no `Cargo.lock`
- [x] `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando

## Notas

- A seção 12 do GDD é um resumo de "Implementada". O calendário e a duração foram para "Estrutura da run", a dificuldade para o fim de "Ondas", e o que é do bot para o `CLAUDE.md`.
- Os números das seções da v10 no GDD foram comparados com os do `Balance`, um a um, depois do último ajuste. A curva das Ondas, que só tinha os números do Reinado, agora traz também os de antes do primeiro Chefe.
- Corrigido no caminho: o GDD chamava a Venda rápida do Mercador de "Venda apressada".
- Links e âncoras de GDD, glossário, `CLAUDE.md`, README e ADRs conferidos com um script; nenhum quebrado.
- Versão 0.7.0 no `Cargo.toml` e no `Cargo.lock`.
- Os tickets 05, 06 e 07 seguem abertos. Se mudarem algum número, o GDD muda junto.
