# 05: FPS da horde com o exército no teto

**What to build:** uma pessoa confirma que o jogo não trava com 250 tropas, 50 convertidos e 250 inimigos. Se travar, o teto de tropas desce, e a Força extra mantém o poder.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** etapa 1, 05 (Teto de 250 tropas com Força extra); etapa 3, 16 (Medição da etapa 3); etapa 7, 09 (Renegados)

**Encaixe:** etapas 1, 3 e 7: teto de 250 tropas com Força extra, a demo `horde` com os 50 convertidos, e os Renegados.

**Área de código:** nenhuma; só o teto de tropas em `core` (balance), se precisar descer.

**Status:** ready-for-human

- [ ] Três medições em release numa máquina com placa de vídeo, com a média de cada uma anotada
- [ ] A mediana das três é de pelo menos 50 quadros por segundo, com o teto final anotado
- [ ] As notas dizem a máquina, o sistema e a resolução

## Passo a passo

1. Feche os outros programas, ligue o computador na tomada e deixe a tela desbloqueada.
2. Na pasta do projeto, atualize e compile:
   ```sh
   git pull
   cargo build --release
   ```
3. Rode a demo três vezes. Não minimize nem cubra a janela; ela fecha sozinha depois da luta:
   ```sh
   JUEGO_SCREENSHOT=/tmp/horde.png JUEGO_DEMO=horde cargo run --release
   ```
4. Depois de cada vez, copie para as notas a linha do terminal com a média de FPS da luta.
5. Pegue o valor do meio dos três.
   - **50 ou mais**: marque os critérios e feche o ticket.
   - **Menos de 50**: peça ao Claude: "No ticket 05 da etapa 9 da v10, desça o teto de tropas vivas em 50 (só esse número, mais GDD, testes e a demo horde, que deve usar o teto do balanceamento)". Depois volte ao passo 2.
6. Se nem com 100 tropas chegar a 50, pare e anote: o problema não é o teto, e a decisão é do Luis.

## Observações

- A v8 media 50 a 60 numa cena com 500 tropas contra 250 inimigos, mais pesada que esta. O registro dela desconfia de um limite de quadros do sistema, então passar de 60 não é esperado.
