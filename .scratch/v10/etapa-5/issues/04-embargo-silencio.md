# 04: Embargo Silêncio

**What to build:** no dia do Silêncio, nenhum Poder pode ser usado na Batalha, e o jogador vê isso na barra de Poderes antes de lutar.

**Blocked by:** 03 (Embargo anunciado, com Portões fechados)

**Bloqueio externo:** nenhum

**Área de código:** cards (Poderes), ui (barra de Poderes), rounds, bot

**Status:** ready-for-agent

- [ ] Silêncio entra no sorteio e só sai se o jogador tiver um Poder no dia do anúncio
- [ ] Na Batalha do dia, o uso de qualquer Poder é recusado sem gastar uso nem mostrar efeito
- [ ] Os Poderes aparecem apagados no Planejamento e na Batalha do dia, e tentar usar um mostra "Silêncio: sem Poderes hoje"
- [ ] Comprar um Poder nesse dia continua permitido, e efeitos de Decreto, Melhoria ou Lendária que não são uso de Poder pelo jogador continuam valendo
- [ ] O bot não tenta usar Poderes nesse dia
- [ ] Cenário no `Sim`: um Poder com alvo e um sem alvo são recusados no dia e funcionam na Batalha seguinte, com todos os usos
- [ ] Teste puro: sem Poder, o Silêncio não é possível
- [ ] GDD: a linha do Silêncio vai para a tabela definitiva de Embargos
