# 07: Embargo Jejum

**What to build:** no dia do Jejum, nenhuma cura funciona, nem do jogador nem dos inimigos, e nenhum Escudo nasce dela.

**Blocked by:** 03 (Embargo anunciado, com Portões fechados)

**Bloqueio externo:** nenhum

**Encaixe:** Cartas de cura criadas por outras etapas entram na lista de fontes quando existirem

**Área de código:** units (cura, Escudo, Exaustão), board (Doutrinas e Especializações que curam), rounds (Traço Regenerante, reforços do Profeta), ui

**Status:** done

### Prefactor

- [x] A trava de cura da Exaustão hoje tem outros dois papéis: diz que a Exaustão já começou e cala os reforços do Profeta. Esses dois passam a ler a própria Exaustão, e a trava passa a ser só de cura, com mais de um motivo possível. Sem mudança de comportamento, com os testes atuais da Exaustão passando
- [x] Toda cura de unidade passa pelo ponto único que respeita a trava: monges, Cura em área, regeneração do Altar, pulso da Catedral, Mártires, Relicário, Relíquia caída, Entrega, Sede, Cura divina e o Traço Regenerante

### Jejum

- [x] Entra no sorteio e só sai se houver uma fonte de cura no dia do anúncio
- [x] Uma função pura diz se há fonte de cura, lendo Tabuleiro, Decretos e Poderes: Monastério, Altar ao alcance de tropa, Catedral, Mártires, Cura divina e o Quartel com Sede. A recuperação do castelo no Espólio não conta
- [x] Na Batalha do dia, nenhuma dessas curas age, dos dois lados, e a Égide não gera Escudo
- [x] A Purificação não fere, porque não há cura; a Entrega não mata o monge à toa
- [x] Os monges seguem as tropas sem curar, e a Cura divina continua podendo ser usada, sem efeito, com aviso na barra de Poderes
- [x] A Exaustão ainda começa na hora certa, com o aviso na tela, e o Profeta ainda chama reforços até ela
- [x] A Casa da Fé continua recuperando o castelo no Espólio
- [x] Cenários no `Sim`: um por fonte de cura, sem recuperar vida nem ganhar Escudo no dia e curando no seguinte; Exaustão e Profeta sob Jejum
- [x] Testes puros das fontes de cura, uma a uma, e do estado sem nenhuma
- [ ] GDD: a linha do Jejum vai para a tabela definitiva de Embargos, com a lista de fontes de cura _(vai no commit de documentos da etapa)_

## Notas

- O ponto único é `TroopHealing`, com dois motivos (`exhausted` e `fasting`). `Exhaustion::begun` guarda o começo da Exaustão, que o aviso e o Profeta leem.
