# 09: Documentação e versão da v10

**What to build:** fechar a v10: quem abre o GDD, o glossário ou o `CLAUDE.md` lê o jogo como ele está, sem nada "planejado".

**Blocked by:** 08 (Relatório final, outras seeds e Brasões I a V)

**Bloqueio externo:** nenhum

**Área de código:** nenhuma; só documentação e a versão do jogo.

**Status:** ready-for-agent

- [ ] A seção 12 do GDD vira um resumo de "Implementada", como a seção 11, dizendo em que seções as regras estão
- [ ] Nada se perde nessa redução: cada regra que ainda estiver na seção 12 (calendário, duração, dificuldade, o que sobrar) vai para a seção do seu assunto, e o que é do bot vai para o `CLAUDE.md`
- [ ] Os números do GDD são os do balanceamento final, inclusive o teto de tropas e os dias de Audiência
- [ ] O `GLOSSARY.md` não tem mais a parte "Planejado para a v10": cada termo fica junto do seu assunto, definido como foi implementado
- [ ] O `CLAUDE.md` descreve os argumentos novos do bot, o que o relatório passou a mostrar, as demos novas, e aponta `.scratch/v10/baseline.txt` e `.scratch/v10/relatorio-final.txt`
- [ ] Os trechos do `CLAUDE.md` que a v10 mudou estão certos: tropas da `horde`, abas do Conselho e a demo `council`
- [ ] Os links da documentação para seções do GDD e para os ADRs funcionam
- [ ] A versão do jogo sobe de 0.6 para 0.7.0, no `Cargo.toml` e no `Cargo.lock`
- [ ] `cargo fmt`, `cargo clippy --all-targets` sem avisos e `cargo test` passando
