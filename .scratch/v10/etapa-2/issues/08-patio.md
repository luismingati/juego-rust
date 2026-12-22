# 08: Pátio

**What to build:** uma Melhoria cercada na Cruz por quatro construções diferentes conta duas vezes em toda a Área de influência dela, como se houvesse duas no mesmo Lote.

**Blocked by:** 01 (Leitura das Plantas)

**Bloqueio externo:** nenhum

**Encaixe:** A Melhoria Gêmea da etapa 1 usa o mesmo ponto do cálculo: quem chegar primeiro cria a contagem, e o outro multiplica nela

**Área de código:** board (Área de influência e Ficha), units, cards

**Status:** done

- [x] O cálculo da Área de influência passa a ter, por Melhoria, quantas vezes ela conta: 1 por padrão, 2 no Pátio, mais 1 por nível do tipo de Planta
- [x] Vale em toda a área da Melhoria, não só nos quatro Lotes do desenho
- [x] Porcentagens e quantidades somam de novo (Forja, Estandarte, Altar, Muralha, Oficina, Farol, Santuário, Cemitério, Tesouraria, Troféus, Cofre-forte), e o Arsenal multiplica de novo; a Grande obra continua valendo sobre elas
- [x] Arena: dobra o bônus, mas cada abate continua entrando uma vez só no acumulado
- [x] Nas Lendárias, o que é quantidade conta de novo (as voltas da Legião) e o que é "tem ou não tem" fica igual (Baluarte, Tambores)
- [x] O Espelho no meio não forma Pátio
- [x] Quem conta Melhorias distintas (abates da Arena, Lotes de origem na Ficha, alcance que o bot calcula) não vê a mesma Melhoria duas vezes
- [x] A Ficha da construção mostra a Melhoria com "×2" e "Pátio"; a Ficha da Melhoria diz quantas vezes ela conta
- [x] Cenários no `Sim`: o Pátio dobra a Forja do meio; um Estandarte no Pátio vale o dobro também na ponta da Linha, fora do desenho; dois Arsenais em um dão ×2,25; a Arena no Pátio dobra o bônus sem dobrar os abates; desfazer o desenho volta ao normal; com nível 1 a Melhoria conta três vezes
- [ ] GDD: o Pátio passa para a forma definitiva _(documentos: feitos de uma vez no fim da etapa)_
