# Eixo A — Abordagens e teorias em disputa

> Documento da revisão bibliográfica profunda (Sylva P0). **Data da campanha de verificação: 18/10/2026.**
> Este documento **não** repete as anotações de `01-referencias-anotadas.md`; ele **posiciona** o
> Sylva dentro das controvérsias identificadas, citando cada fonte pelo código de status adotado.
> **Diagnóstico cético** (aplicado em todo o eixo): cada "disputa" abaixo foi aberta por nós a
> partir de uma leitura da literatura verificada — não existe, nas fontes consultadas, nenhuma
> controvérsia nomeada ou campo com posição consolidada sobre "ecossistemas computacionais como
> Odum". O que existem são disputas **adjacentes** que o Sylva herda implicitamente ao adotar
> metáforas e métricas ecológicas. Trate cada seção como tensão real entre papers verificados,
> e não como debate do qual o Sylva já participa.

---

## A1. Diversidade × estabilidade: o clássico que H1 não pode ignorar

**A disputa.** Odum (1969) propôs que comunidades mais maduras e diversas são mais estáveis —
tese que virou pedra angular da ecologia de paisagem e do próprio Quadro 9-1
[✅ CR `10.1126/science.164.3877.262`]. May (1972) mostrou, formalmente, que conectividade,
diversidade e força de interação **não** garantem estabilidade em modelos lineares — ou seja,
"mais complexo = mais estável" não se sustenta como lei geral [✅ CR `10.1038/238413a0`].
Ives & Carpenter (2007) refinaram: a relação diversidade–estabilidade é **contingente** à
estrutura de interações e ao tipo de estabilidade medido [✅ CR `10.1126/science.1133258`].

**Onde o Sylva entra.** H1 (diversidade → resiliência) é literalmente a tese de Odum aplicada a
agentes de software. A literatura verificada mostra que essa tese **só sobrevive restrita**:
diversidade protege contra falhas **correlacionadas**, quando a independência estrutural é
demonstrada — Knight & Leveson (1986) mostraram que sistemas de N versões independentes falham
em coincidência com frequência estatisticamente relevante, o que corrói a premissa de redundância
[✅ CR `10.1109/TSE.1986.6312924`].

**Posição defensável para o Sylva.** H1 deve ser enunciada como: *diversidade funcional reduz a
propagação de falhas correlacionadas quando a independência de falhas é verificada*. O desenho de
E2 (diversidade vs. monoculture) já está alinhado; a análise **deve medir a independência de falhas**
(ex.: matriz de correlação de falhas entre espécies sob o mesmo shock), não presumi-la. Sem esse
passo, E2 apenas reproduziria o experimento de NVP com um resultado conhecido e desfavorável.

---

## A2. Duas tradições de "ecossistema digital": inspiração vs. engenharia reversa

**A disputa.** Há, na literatura verificada, duas famílias incomunicáveis:

1. **Linha "digital ecosystems" (inspiração)** — Briscoe & De Wilde (2009) e a linha INRIA
   (Baudry & Monperrus 2012; DIVERSIFY 2014) usam ecologia como **metáfora organizativa e de
   diversidade auto-organizada** em software [✅ CR `10.1145/1643823.1643832`; ✅ ax `arXiv:1205.1102`;
   ✅ CR `10.1109/CSMR-WCRE.2014.6747203`]. Manikas & Hansen (2013) revisaram o campo e concluíram
   que "ecossistema de software" é usado de forma **inconsistente e sem modelo operacional comum**
   [✅ CR `10.1016/j.jss.2012.12.026`].
2. **Linha "ecological modeling" (engenharia)** — onde ecologia entra como **modelo quantitativo
   verificável**: Ulgiati/Odum/Bastianoni (1994) e Ulgiati (2026) em emergy e análise de sustentabilidade
   [✅ CR `10.1016/0304-3800(94)90064-7`; ✅ CR `10.1016/j.ecolmodel.2025.111435`], e os trabalhos
   de ecologia computacional citados pelo Handbook of Ecological Modeling (2023) [✅ CR `10.1201/9781003276142`].

**Posição do Sylva.** O Sylva pertence à família (2), não à (1) — mas **herda o ônus retórico da (1)**
por usar o vocabulário "ecossistema digital". A defesa é distinguir explicitamente: o Sylva não
propõe que software "é como" um ecossistema; ele instancia **mecanismos quantitativos** (P/R,
tolerâncias, ciclos fechados, sucessão) com métricas mensuráveis. Citação obrigatória: Manikas &
Hansen (2013) como advertência terminológica, e a linha INRIA como precedente honesto.

---

## A3. Autonômico × orgânico × ecológico: três respostas à gestão de sistemas distribuídos

**A disputa.** Kephart & Chess (2003) definiram a computação autonômica como sistema
autorregulado com os quatro pilares (self-*, analogia ao sistema nervoso central)
[✅ CR `10.1109/MC.2003.1160055`]. Schmeck (2010; 2011) propôs o movimento oposto —
computação **orgânica**, inspirada no sistema nervoso **autônomo** e em enxames biológicos
[✅ CR `10.1145/1837909.1837911`; ✅ CR `10.1007/978-3-642-24603-6_2`]. Branke et al. (2006)
advertisaram que metáforas biológicas mal calibradas produzem sistemas imprevisíveis
[✅ CR `10.1109/ISoLA.2006.19`]. O ecossistema (Odum, Levin 1998 `10.1007/s100219900037`)
é uma **terceira** inspiração: hierarquia, sucessão, ciclos — não controle centralizado nem
reflexos.

**Posição do Sylva.** Sylva não é autonômico no sentido de Kephart & Chess (não há
gerenciador self-* orquestrador), nem orgânico no sentido de Schmeck (não há enxame de
agentes idênticos simples). Ele é **ecossistema**: espécies funcionais distintas, sucessão,
ciclos biogeoquímicos, fronteira de invariantes. Isso é uma posição legítima na litania
Kephart→Schmeck→Sylva, mas **só se for defendida explicitamente**; caso contrário, qualquer
revisor da área de autonomic computing lerá o Sylva como uma variante mal especificada de
computação orgânica.

---

## A4. Sucessão: dois modelos ecológicos concorrentes para H4

**A disputa.** O modelo clássico de facilitação (Connell & Slatyer 1977) descreve sucessão como
sequência previsível onde espécies facilitam as seguintes [✅ CR `10.1086/283241`]; os modelos
alternativos (tolerância e competição) permitem sequências **não** determinísticas. A ecologia
de sistemas prevê ainda que perturbações severas podem empurrar o sistema para outro estado
estável (Scheffer et al. 2001 [✅ CR `10.1038/35098000`]), e May (1977) mostrou que modelos
não-lineares simples geram ciclos e caos [✅ CR `10.1038/269471a0`].

**Posição do Sylva.** H4 (sucessão mais rápida que reconstrução monolítica) assume um tipo de
sucessão. O Sylva deve **escolher e declarar** qual modelo de Connell & Slatyer instancia —
provavelmente facilitação, dada a ordem funcional (fixadores → decompositores → clímax
verificado pelo hasher). Mas E3 deve estar desenhado para **descartar** o modelo competitivo
(tolerância): se a primeira função essencial não vier da espécie inicial prevista mas de uma
colonização estocástica, H4 é qualificada. O determinismo do Sylva (semente fixa) é uma
vantagem experimental: permite separar os três modelos com séries temporais exatas.

---

## A5. O esquema r/K do Quadro 9-1: útil como *continuum*, insustentável como lei

**A disputa.** Odum & Barrett (5ª ed.) organizam o Quadro 9-1 (24 atributos do desenvolvimento)
em torno do eixo r/K [⚠️ NV — livro não verificado nesta rodada; 📄 local via excertos em
`docs/referencias/Odum_Fundamentos_Excertos.md`]. A ecologia contemporânea superou a
dicotomia r/K: Reznick et al. (2002) mostraram, com *Gambusia*, que a escolha de história de
vida não segue o continuum r-K predito [✅ CR `10.1890/0012-9658(2002)083[1509:RAKSRT]2.0.CO;2`].

**Posição do Sylva.** P0.Od.2 (mapear o Quadro 9-1 a métricas Sylva) é valioso, mas deve
ser implementado como **painel de métricas independentes**, não como um índice escalar r→K.
Dois motivos: (i) o eixo r/K é criticado como lei biológica; (ii) no Sylva, P/R, diversidade,
tolerância e ciclos podem evoluir em direções distintas — colapsá-los num eixo único perde
informação e cria falsa aparência de validação ecológica. Citar Reznick et al. (2002) como
justificativa metodológica.

---

## A6. Emergy vs. recursos abatos: a contabilidade energética que Sylva não faz

**A disputa.** A escola de Odum (HT) quantifica sustentabilidade em **emergy** (energia solar
equivalente acumulada) — Ulgiati, Odum & Bastianoni (1994) derivam índices de sustentabilidade
a partir de contabilidade energética [✅ CR `10.1016/0304-3800(94)90064-7`]; Ulgiati (2026)
revisita a fronteira da modelagem ecológica com emergy e análise de redes [✅ CR `10.1016/j.ecolmodel.2025.111435`].

**Posição do Sylva.** O Sylva usa **recursos abstratos** (bytes, ticks, energia de cópica) —
não faz contabilidade termodinâmica. Isso é honesto (o ecossistema simulado não é físico), mas
gera um risco de **falsa analogia quantitativa**: métricas Sylva não são emergy e não devem
ser comparadas a ela. A lição útil de Ulgiati é **metodológica**: a ecologia de Odum é
quantitativa e contábil — Sylva deve manter a contabilidade (P/R, razão de fechamento de
ciclos, integral de perda) no mesmo espírito, mesmo que as unidades sejam abstratas.
Explicitar isso nos docs de métricas evita a crítica "metáfora sem números".

---

## A7. Estabilidade de interação vs. estabilidade de domínio (o problema do erro de modelagem)

**A disputa.** Knight & Leveson (1986) provaram que a suposição de independência de falhas —
base de sistemas NVP e de redundância — falha na prática quando os erros de modelagem são
compartilhados [✅ CR `10.1109/TSE.1986.6312924`]. May (1972) e Ives & Carpenter (2007)
mostram o análogo ecológico: a estabilidade depende da **estrutura** das interações, não da
diversidade bruta [✅ CR `10.1038/238413a0`; ✅ CR `10.1126/science.1133258`].

**Posição do Sylva.** Esta é a disputa que ameaça diretamente E2. Se todas as espécies Sylva
compartilham o mesmo motor de execução, o mesmo allocator e o mesmo scheduler, então a
"independência" é estruturalmente fraca — análogo ao erro de modelagem comum de Knight &
Leveson. **Ação derivada**: E2 deve incluir uma variante onde espécies são implantadas em
caminhos de execução distintos (ou com tolerâncias ativamente distintas) e medir a
correlação de falhas. Sem isso, E2 mede robustez do motor, não resiliência da diversidade.

---

## A8. Borda do caos: conectividade ótima não é nem global nem fixa (H3, E8)

**A disputa.** Langton (1990) mostrou que o comportamento computacional emergente e complexo surge na **transição de fase** entre ordem e caos em autômatos celulares — conectividade intermediária supera ambos os extremos [✅ CR `10.1016/0167-2789(90)90064-v`]. Bertschinger & Natschläger (2004) formalizaram o mesmo resultado em redes recorrentes: o cálculo temporal complexo só ocorre **perto da fronteira crítica** [✅ CR `10.1162/089976604323057443`]. A tensão com A1 é simétrica: May (1972) mostrou que conectividade alta *destabiliza*; Langton mostra que conectividade zero *não computa*. A zona útil é intermediária.

**Posição do Sylva.** H3 (copas adaptativas) é a tese de Langton aplicada a ecossistemas computacionais: nem comunicação global (alto custo, risco de ressonância) nem raio fixo (falha em densidades variáveis). **Porém**: Langton e Bertschinger trabalham com redes homogêneas; o Sylva tem espécies assimétricas e fronteira de invariantes — a "borda" do Sylva não é um parâmetro de conectividade, é uma faixa de regime. **Ação derivada**: E8 deve medir a posição do regime (conectividade média × diversidade × força de interação) e testar se existe um ótimo intermediário — a previsão de Bertschinger é falsificável no desenho de E8. Se o Sylva ótimo estiver na fronteira entre "Global" e "Raio fixo", H3 ganha apoio quantitativo forte; se estiver em um dos extremos, H3 é refutada.

---

## Síntese do Eixo A

| Disputa | Referências verificadas | O que o Sylva deve fazer |
|---|---|---|
| A1 diversidade×estabilidade | Odum 1969; May 1972; Ives & Carpenter 2007; Knight & Leveson 1986 | Restringir H1; medir independência de falhas em E2 |
| A2 inspiração vs. engenharia | Briscoe 2009; Baudry 2012/2014; Manikas & Hansen 2013 | Posicionar-se como modelagem quantitativa, citar precedentes |
| A3 autonômico×orgânico×ecológico | Kephart & Chess 2003; Schmeck 2010/2011; Branke 2006; Levin 1998 | Declarar explicitamente a terceira via ecológica |
| A4 modelos de sucessão | Connell & Slatyer 1977; Scheffer 2001; May 1977 | Escolher modelo; desenhar E3 para descartar alternativas |
| A5 r/K superado | Reznick et al. 2002; Odum & Barrett (⚠️ NV) | Quadro 9-1 como painel, não eixo escalar |
| A6 emergy vs. abstrato | Ulgiati et al. 1994; Ulgiati 2026 | Manter contabilidade abstrata; jamais comparar a emergy |
| A7 erro comum de modelagem | Knight & Leveson 1986; May 1972 | Variante E2 com execução independente |
| A8 borda do caos | Langton 1990; Bertschinger & Natschläger 2004 | E8 mede posição do regime e testa ótimo intermediário |

**Aviso do eixo**: nenhuma das disputas acima foi nomeada, discutida ou citada em literatura
específica sobre ecossistemas computacionais de agentes determinísticos — elas são disputas
**herdadas** por analogia. O Sylva entra nelas pela escolha de vocabulário e métricas, e deve
assumir essa entrada explicitamente.
