# 07: 3ª Especialização

**What to build:** a escolha do nível 3 passa a oferecer 3 Especializações. A nova opção de cada construção é uma ponte com outra mecânica:
- **Quartel, Guarda real:** guerreiros com Peso muito maior no Choque de linhas.
- **Lançaria, Caçadores:** os lanceiros perseguem Corredores (exceção à regra de que tropas não perseguem Corredores) e causam dano dobrado neles.
- **Arquearia, Flechas de caça:** abates dos arqueiros desse Esquadrão dão ouro extra.
- **Monastério, Relicário:** a morte de um monge dispara o efeito do Mártires duas vezes e, sem o Decreto, uma cura pequena em volta.
- **Torre, Torre de vigia:** dano dobrado em Sitiantes.

Mercado e Alojamento continuam sem Especialização.

**Blocked by:** 02 (Tela de escolha genérica)

**Status:** ready-for-agent

- [ ] As 5 opções novas com nome e texto; a tela mostra 3 opções; números no `Balance`
- [ ] Testes que fixavam "2 opções" atualizados para 3
- [ ] Teste no `Sim`: a Guarda real vence um choque que antes era empate de Peso
- [ ] Teste no `Sim`: lanceiros Caçadores alcançam e matam um Corredor
- [ ] Teste no `Sim`: Flechas de caça rendem mais ouro por abate do que a Arquearia sem ela
- [ ] Teste no `Sim`: a morte de um monge Relicário cura aliados em volta, com e sem o Mártires (com o Decreto, em dobro)
- [ ] Teste no `Sim`: a Torre de vigia mata um Sitiante mais rápido que a Torre comum
- [ ] A Ficha mostra a Especialização nova
