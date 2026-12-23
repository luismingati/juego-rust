# 18: Integração com a Audiência

**What to build:** a Audiência só oferece Pactos que cabem na regra da Casa e na Provação da run.

**Blocked by:** 05: Regras alternativas do Ferro e da Moeda; 09: Provação: Sem lei; 12: Provação: Reino de vidro

**Bloqueio externo:** etapa 4, 08 (Pactos de ouro: Agiota e expansão do Mestre de obras); etapa 4, 10 (Pactos de socorro: Abadessa e Decreto da Bruxa); etapa 4, 12 (O Arauto); etapa 4, 15 (Selos por Pacto: Bruxa e Ferreiro)

**Encaixe:** etapa 4: Audiência, com os Pactos do Agiota, da Bruxa, da Abadessa e do Arauto e a função pura que diz se um Pacto cabe

**Área de código:** rounds ou o assunto criado pela Audiência, meta, economy

**Status:** done

- [x] Moeda sem Juros: os dois Pactos do Agiota não cabem, e ele não é sorteado
- [x] Sem lei: não cabem os Pactos que dão Decreto (o segundo da Bruxa, a Égide da Abadessa e o segundo do Arauto); o visitante vem só com o outro, ou não vem se nenhum couber
- [x] Reino de vidro: a cura da Abadessa não cabe; junto com o resto, a Bruxa ainda pode cortar 20% da vida máxima
- [x] Um visitante que perdeu os dois Pactos continua disponível e não conta como já visto
- [x] As exceções entram na função que já diz se um Pacto cabe, sem uma segunda lista
- [x] O limite do Peso do ouro cai na hora se um Pacto gastar o ouro
- [x] Cenários no `Sim`: para cada regra, cem Audiências com a run no estado certo nunca trazem o Pacto proibido
- [x] O bot com Provação e Pacto forçados que não combinam avisa no relatório que o Pacto não aconteceu
- [x] GDD: as exceções na seção definitiva da Audiência

## Notas

Além da lista do ticket: em Sem lei, a Guerra do Arauto só aceita Facção que ainda dá carta na run (Amarela ou Roxa), porque ela promete a carta de Facção. A Paz continua com as três. O Reflexo da Bruxa segue valendo no Reino de vidro.
