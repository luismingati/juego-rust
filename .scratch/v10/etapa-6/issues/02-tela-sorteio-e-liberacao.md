# 02: A tela da escolha, o sorteio e a liberação

**What to build:** no dia 1, o jogador vê três Presságios com a regra inteira e escolhe um ou recusa. Só aparecem os liberados pelo Perfil que combinam com as Relíquias equipadas. Um Perfil antigo já tem os que os marcos dele abrem.

**Blocked by:** 01 (O Presságio na fila e a primeira Mão que espera)

**Bloqueio externo:** nenhum

**Área de código:** meta, ui, rounds, bot, debug

**Status:** done

- [x] A tela mostra três opções lado a lado, com nome e regra inteira, e um botão para recusar. O Tabuleiro e a Onda do dia continuam visíveis, e a Mão aparece com a revelação normal depois da resposta
- [x] Função pura de liberados por Perfil: os cinco primeiros sempre; Segunda vida com uma Vitória ou mais; Reino pequeno com o melhor dia em 20 ou mais; Tempestade com vitória no Brasão I ou maior. O Perfil não grava nada novo
- [x] Função pura de exclusão: o Mapa do Batedor tira Sem volta e as Terras Férteis tiram Reino pequeno. Casas e Brasões não excluem nada
- [x] O sorteio tira três diferentes entre os liberados, permitidos e já com efeito no jogo. Com menos de três, mostra os que houver; sem nenhum, não abre a tela
- [x] O sorteio depende da seed, mas não consome o sorteio principal da run: recusar continua dando a mesma run
- [x] Cenários no `Sim`: a run começa pedindo o Presságio, sem Mão; Perfil vazio nunca oferece os três bloqueados em muitas seeds; Perfil com os marcos oferece; cada Relíquia tira o seu
- [x] A política aleatória sorteia por igual entre as opções e a recusa; a gulosa e a poupadora recusam. A mesma seed dá a mesma run
- [x] Demo `omen` com as três opções de texto mais longo, conferida em captura e listada no `CLAUDE.md`
- [ ] GDD: escolha, sorteio, exclusões, liberação e a linha "Presságio" da tabela do bot na forma definitiva

## Notas para quem implementa

- Pode ser feito em paralelo com os efeitos. Para conferir a tela antes deles, a demo recebe as opções prontas.

## Notas

- A tela fica no pé da janela, no lugar da Mão, para deixar o Tabuleiro e a Onda à mostra.
- "Vence no Brasão I" conta a vitória no Brasão I ou em qualquer Brasão maior.
- GDD e `CLAUDE.md` fecham juntos no fim da etapa; a frase da demo está em `.scratch/v10/demos/omen.md`.
