# 06: Embargo Um de cada

**What to build:** no dia deste Embargo, só a construção de maior nível de cada tipo luta com força total. As repetidas lutam com metade da vida e do dano, e o Tabuleiro mostra quais são.

**Blocked by:** 02 (A construção mais antiga), 05 (Flanco fechado e Torres mudas: a função de quem luta e a marca no Tabuleiro)

**Bloqueio externo:** nenhum

**Área de código:** board (Esquadrões, Ficha, view), buildings (Torres), rounds

**Status:** ready-for-agent

- [ ] Um de cada entra no sorteio e só sai com duas construções que lutam do mesmo tipo. Mercados e Alojamentos repetidos não contam
- [ ] A comparação usa o nível pago; no empate, vale a construção mais antiga
- [ ] As repetidas geram o Esquadrão do mesmo tamanho, com metade da vida e do dano. A metade entra depois de todos os outros bônus e multiplicadores
- [ ] A Torre repetida atira com metade do dano. O Monastério repetido tem monges com metade da vida; a cura não muda
- [ ] Vale também para quem volta à vida durante a Batalha
- [ ] No dia, as repetidas aparecem meio apagadas no Tabuleiro, diferentes das que não lutam, e a Ficha mostra a vida e o dano já cortados com o motivo
- [ ] Subir o nível, construir ou mover no Planejamento do dia atualiza quem luta com força total
- [ ] Cenário no `Sim`: dois Quartéis de níveis diferentes e duas Torres iguais lutam com a força certa no dia e com força total no seguinte
- [ ] Testes puros: Embargo possível, empate por antiguidade e tipos diferentes sem corte
- [ ] GDD: a linha vai para a tabela definitiva de Embargos, com o desempate
