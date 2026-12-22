# 01: Leitura das Plantas

**What to build:** o jogo passa a reconhecer as quatro Plantas do reino em qualquer Tabuleiro, real ou hipotético, e a dizer o que muda entre dois Tabuleiros. É o prefactor da etapa: ainda não há bônus nem tela, mas tudo o que vem depois lê daqui.

**Blocked by:** None (can start immediately)

**Bloqueio externo:** nenhum

**Área de código:** board, core (balanceamento)

**Status:** ready-for-agent

- [ ] Uma função pura recebe o Tabuleiro e devolve as Plantas formadas, cada uma com tipo, Lotes do desenho e Lotes que ganham o bônus; o resultado nunca é guardado
- [ ] Fileira: 3 ou mais construções iguais seguidas na horizontal, tomada na maior extensão; na vertical não vale
- [ ] Praça: 4 construções diferentes num 2×2
- [ ] Guarnição: 4 construções iguais entre si na Cruz de uma construção diferente delas; só a do meio ganha
- [ ] Pátio: 1 Melhoria com 4 construções diferentes na Cruz; o Espelho no meio não forma Pátio
- [ ] Vale o tipo original da construção: nível, Especialização e Lendária não mudam o desenho; Mercado e Alojamento contam; uma Melhoria ou um Lote vazio interrompe a Fileira
- [ ] Uma construção pode estar em Plantas de tipos diferentes; a mesma Planta conta uma vez só por construção, mesmo no encontro de duas Praças
- [ ] Os números ficam no balanceamento: Fileira e Praça em 40%, Guarnição em +2 níveis, Pátio com 2 contagens, e o ganho por nível da Planta (+20 pontos, +20 pontos, +1 nível, +1 contagem)
- [ ] O nível de cada tipo de Planta existe no estado da run, começa em zero, volta a zero na run nova e sobrevive à expansão. Sugestão: guardar junto do Tabuleiro, para a cópia hipotética, a Ficha e a atualização das Torres o lerem sem parâmetro novo
- [ ] Uma segunda função pura compara dois Tabuleiros e devolve as Plantas que se formam, as que se desfazem e as que só mudam de tamanho (uma Fileira de 3 que vira 4 não se desfaz)
- [ ] Testes puros de cada Planta: no 3×3, na borda, no 5×5, com sobreposição e quase formada; e da diferença ao jogar, mover, trocar de lugar, esvaziar um Lote e expandir (expandir nunca forma nem desfaz nada)

A demo de lógica em `.scratch/v10/prototipos/plantas-logica.js` serve de referência para as sobreposições, com três ressalvas: o padrão dela aceita o meio igual aos quatro na Guarnição, usa 20% na Fileira e na Praça, e não tem o Pátio. Valem as regras acima.
