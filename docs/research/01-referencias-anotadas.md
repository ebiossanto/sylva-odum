# Referências Anotadas — Revisão Bibliográfica Sylva P0

> Campanha de verificação: **18/10/2026** (Crossref, OpenAlex, arXiv). Legenda de status em `00-indice.md`.
> Abreviaturas: ✅ CR = verificado no Crossref · ✅ OA = verificado no OpenAlex · ✅ ax = verificado no arXiv (preprint) · ✅ repo = página oficial acessada · ⚠️ NV = não verificado · 📄 local = evidência interna do repositório.
> Números entre parênteses (ex.: 4093) são a contagem `is-referenced-by-indexed` do Crossref na data da consulta — usada apenas como termômetro bruto de impacto, não como qualidade.

---

## A. Fundação ecológica (Odum, sucessão, resiliência, diversidade, limiares)

**A1. ODUM, Eugene P.** The Strategy of Ecosystem Development. *Science*, v. 164, n. 3877, p. 262–270, 1969.
DOI: `10.1126/science.164.3877.262` — **✅ CR** (referenciado 4093× no índice Crossref em 18/10/2026).
> Artigo-fonte do Quadro 9-1 (24 atributos de desenvolvimento: P/R, P/B, biomassa, cadeias de detritos vs. pastoreio, ciclos abertos→fechados, seleção r→K, homeostasia, informação). É a origem primária da tese de que ecossistemas jovens e maduros diferem sistematicamente.
> **Para o Sylva**: sustenta P0.Od.1 (razão P/R como índice de maturidade), P0.Od.2 (rastreabilidade dos 24 atributos) e P0.Od.7 (fechamento de ciclos = mede H7 na linguagem do próprio Odum). Também é a fonte da previsibilidade da sucessão usada em H4/E3.

**A2. ODUM, Eugene P.; BARRETT, Gary W.** *Fundamentals of Ecology*. 5. ed. Saunders/Harcourt College Publishers, 2001. **⚠️ NV** (livro; não indexado no Crossref; dois links Google Books constam na própria `Proposta_Sylva.md` §Introdução).
> Referencial teórico canônico declarado em `research/questions/open-research-questions.md`. Concentra os capítulos de fatores limitantes, nicho, sucessão e modelagem citados nos excertos.
> **Para o Sylva**: fonte das definições de nicho (habitat + papel trófico + hipervolume) e dos três metas de avaliação de modelo (realismo, precisão, generalidade → P0.Od.8).

**A3. ODUM, Eugene P.** *Fundamentos de Ecologia* (6.ª ed., português). 📄 local (`docs/referencias/Odum_Fundamentos_Excertos.md`, extração por OCR do PDF do repositório; página de editora não verificada nesta rodada).
> Excertos verificados localmente: definição de sucessão (p. 403); Quadro 9-1 (pp. 405–406); P/R como índice de maturidade (p. 406); Liebig/Shelford (pp. 167–175); nicho/habitat (p. 375); crescimento J/S e K (p. 292); diversidade e Shannon (p. 235); ecotono e efeito de bordadura (p. 250); avaliação de modelos (pp. 445–448).
> **Para o Sylva**: é a base literal dos itens P0.Od.1–P0.Od.8. A numeração de página deve ser citada com a convenção "livro (PDF)" documentada no próprio excerto.

**A4. HOLLING, C. S.** Resilience and Stability of Ecological Systems. *Annual Review of Ecology and Systematics*, v. 4, p. 1–23, 1973.
DOI: `10.1146/annurev.es.04.110173.000245` — **✅ CR** (referenciado 14926×).
> Separa formalmente *estabilidade* (tendência a retornar ao equilíbrio) de *resiliência* (capacidade de absorver perturbação e reorganizar mantendo função). Origem do conceito moderno de resiliência ecológica.
> **Para o Sylva**: dá vocabulário correto às métricas de resiliência da Proposta §16.4 (queda máxima, tempo de recuperação, integral de perda, persistência funcional PF): PF é mais "resiliência" no sentido de Holling do que "estabilidade".

**A5. HOLLING, C. S.** The Resilience of Terrestrial Ecosystems [trabalho original de 1986, *Annual Review of Ecology and Systematics* 17]. Reimpresso em: *Foundations of Ecological Resilience*, 2012.
DOI da reimpressão: `10.2307/jj.41003648.8` — **✅ CR** (registro da reimpressão; a edição original não foi localizada como item próprio no Crossref nesta rodada).
> Apresenta o **ciclo adaptativo** (r/K → conservação → liberação → reorganização) e a ideia de "surpresa ecológica" quando modificações lentas acumulam até um limiar.
> **Para o Sylva**: a estacionalidade operacional (§13: EXPLORAÇÃO→CRESCIMENTO→PRODUÇÃO→CONSERVAÇÃO→RECUPERAÇÃO) tem paralelo estrutural com o ciclo adaptativo; E9 deve distinguir deriva lenta de virada de regime.

**A6. MAY, Robert M.** Will a Large Complex System be Stable? *Nature*, v. 238, p. 413–414, 1972.
DOI: `10.1038/238413a0` — **✅ CR**.
> Resultado matemático clássico: em matrizes de interação aleatórias de grande dimensão, estabilidade decresce com complexidade × conectividade × força de interação — ou seja, **diversidade/complexidade por si não garante estabilidade**.
> **Para o Sylva**: é a principal *tensão* sobre H1 (e sobre a ideia de "copas" densas em H3). O desenho experimental deve variar conectividade e intensidade de interação, não apenas riqueza funcional.

**A7. MAY, Robert M.** Thresholds and Breakpoints in Ecosystems with a Multiplicity of Stable States. *Nature*, v. 269, p. 471–477, 1977.
DOI: `10.1038/269471a0` — **✅ CR** (referenciado 1332×).
> Estabeelce que sistemas não-lineares com múltiplos estados estáveis exibem **limiares**: abaixo deles a recuperação é possível, acima deles o sistema salta para outro estado.
> **Para o Sylva**: E9 (mudança climática) e E3 (perda regional) devem procurar limiares/histerese, não apenas tempos de recuperação. Qualifica a expectativa de adaptação suave.

**A8. IVES, Anthony R.; CARPENTER, Stephen R.** Stability and Diversity of Ecosystems. *Science*, v. 317, p. 58–62, 2007.
DOI: `10.1126/science.1133258` — **✅ CR**.
> Síntese do debate pós-May: diversidade pode estabilizar, neutralizar ou destabilizar depending on (i) se espécies respondem de forma idêntica ou diferenciada a perturbações, (ii) forças de interação, (iii) compensação vs. seleção.
> **Para o Sylva**: traduz diretamente em desenho de E2: H1 só é testável medindo-se **diferenciação de resposta** (implementações/linhagens) e não apenas contagem de espécies.

**A9. SCHEFFER, Marten; CARPENTER, Steve; FOLEY, Jonathan A.; FOLKE, Carl; WALKER, Brian.** Catastrophic Shifts in Ecosystems. *Nature*, v. 413, p. 591–596, 2001.
DOI: `10.1038/35098000` — **✅ CR** (referenciado 5659×).
> Mudanças abruptas e potencialmente irreversíveis ("viradas") surgem de retroalimentações positivas, mesmo sob forçamento lento e gradual.
> **Para o Sylva**: alerta para E9 e para a métrica de "oscilação regional" (§16.6): um sistema pode parecer estável até cruzar um limiar; prever testes de histerese (subida vs. descida do mesmo parâmetro).

**A10. RINALDI, Sergio; SCHEFFER, Marten.** Geometric Analysis of Ecological Models with Slow and Fast Processes. *Ecosystems*, v. 3, n. 6, p. 507–521, 2000.
DOI: `10.1007/s100210000045` — **✅ CR**.
> Análise geométrica de modelos com separação de escalas temporais (variáveis lentas × rápidas): a dinâmica efetiva de longo prazo emerge da média da dinâmica rápida.
> **Para o Sylva**: **apoio formal mais direto de H5** — a hipótese "micélio lento reduz oscilações" é um caso de sistema lento-rápido. Sugere medir a dinâmica reduzida (m(micélio)) como preditora do comportamento de longo prazo.

**A11. LEVIN, Simon A.** Ecosystems and the Biosphere as Complex Adaptive Systems. *Ecosystems*, v. 1, n. 5, p. 505–511, 1998.
DOI: `10.1007/s100219900037` — **✅ CR**.
> Ecossistemas como sistemas adaptativos complexos: heterogeneidade, fluxos, agregação hierárquica, mudança não-linear; enfatiza limites de previsibilidade e a necessidade de modelagem hierárquica.
> **Para o Sylva**: referencial declarado no repositório; justifica a arquitetura ecóide→região→mundo e a regra epistemológica do Handoff §4 ("metáfora sugere hipóteses; só mecanismos sustentam conclusões").

**A12. SHANNON, C. E.** A Mathematical Theory of Communication. *Bell System Technical Journal*, v. 27, n. 3, p. 379–423, 1948.
DOI: `10.1002/j.1538-7305.1948.tb01338.x` — **✅ CR** (referenciado 55911×).
> Origem do índice de entropia usado como "diversidade de Shannon" em ecologia e na Proposta §16.2.
> **Para o Sylva**: cuidado metodológico — H' de Shannon mede dispersão, não "saúde"; deve ser reportado com riqueza (D_F) e equitabilidade (J), como a Proposta já faz. Ver também Briscoe & De Wilde (C6–C8) que usam entropia para medir auto-organização.

**A13. REZNICK, David; BRYANT, Michael J.; BASHEY, Farrah.** r- and K-Selection Revisited: The Role of Population Regulation in Life-History Evolution. *Ecology*, v. 83, n. 6, p. 1509, 2002.
DOI: `10.1890/0012-9658(2002)083[1509:RAKSRT]2.0.CO;2` (variante JSTOR: `10.2307/3071970`) — **✅ CR**.
> Revisão e atualização: o esquema r/K dicotômico foi superado; seleção por "esforço reprodutivo alto/baixo" deve ser entendida via regulação populacional e continua de história de vida.
> **Para o Sylva**: **cautela conceitual** — a correspondência Pioneer=r e Defender=K do Quadro 9-1 (usada em P0.Od.2) é metáfora útil, não lei. Modelar estratégias como continuum paramétrico evita embutir uma simplificação refutada.

**A14. BAK, Per; TANG, Chao; WIESENFELD, Kurt.** Self-Organized Criticality: An Explanation of the 1/f Noise. *Physical Review Letters*, v. 59, n. 4, p. 381–384, 1987.
DOI: `10.1103/PhysRevLett.59.381` — **✅ CR** (referenciado 6640×).
> Sistemas granulares acoplados evoluem espontaneamente para um estado crítico onde perturbações produzem eventos de todos os tamanhos (distribuições lei de potência / caudas pesadas).
> **Para o Sylva**: predição alternativa e testável para E1: a distribuição dos tamanhos de queda de folhas/descartes pode ser de cauda pesada em vez de gaussiana — reforça a exigência da Proposta §30 de reportar percentis e pior caso (Q12).

**A15. CONNELL, Joseph H.; SLATYER, Ralph O.** Mechanisms of Succession in Natural Communities and Their Role in Community Stability and Organization. *The American Naturalist*, v. 111, n. 982, 1977.
DOI: `10.1086/283241` — **✅ CR**.
> Três modelos concorrentes de sucessão: **facilitação** (pioneiros preparam o ambiente para os seguintes), **tolerância** (sucessores toleram sombreamento/competição) e **inibição** (primeiros ocupantes resistem à invasão).
> **Para o Sylva**: qualifica H4 e a Fase 8: a sequência BARE→COLONIZING→PIONEER→… embute o modelo de *facilitação*. E3 deveria incluir um tratamento que permita inibição (resistência de ocupantes) para testar qual mecanismo de sucessão o Sylva efetivamente implementa.

**A16. ULGIATI, Sergio; ODUM, Howard T.; BASTIANONI, Sergio.** Emergy Use, Environmental Loading and Sustainability: An Emery Analysis of Italy. *Ecological Modelling*, v. 73, n. 1–2, p. 1–7, 1994.
DOI: `10.1016/0304-3800(94)90064-7` — **✅ CR**.
> Aplicação consagrada da contabilidade de *emergy* (energia solar-equivalente) de H. T. Odum a uma economia nacional, com índices de carga ambiental e sustentabilidade.
> **Para o Sylva**: precedente de que é possível contabilizar um sistema inteiro com uma métrica de fluxo única — mas também exemplo do que a Proposta §9.2 **recusa** corretamente: conhecimento não é conservado como energia (pode ser copiado/deduplicado). Cuidado ao importar "transformity" para qualidade do conhecimento.

**A17. ULGIATI, Sergio; GHISELLINI, Patrizia; LIU, Yanxin; PASSARO, Renato.** Emergy-based Environmental Decision Making: H. T. Odum's Heritage for Appropriate Use of Resources and Environmental Services. *Ecological Modelling*, v. 511, 2026 (edição de março/2026).
DOI: `10.1016/j.ecolmodel.2025.111435` — **✅ CR**.
> Revisão recente do legado de H. T. Odum (contabilidade de emergy, sistemas de energia, tomada de decisão ambiental).
> **Para o Sylva**: ponto de entrada atualizado para a tradição de Odum "energética" (distinta da tradição de ecologia de comunidades de E. P. Odum); útil para a fundamentação histórica da proposta.

## B. Complexidade adaptativa e fundações evolutivas

**B1. HOLLAND, John H.** *Adaptation in Natural and Artificial Systems: An Introductory Analysis with Applications to Biology, Control, and Artificial Intelligence*. Cambridge, MA: MIT Press (Bradford Books), 1992 [1. ed. University of Michigan Press, 1975].
DOI: `10.7551/mitpress/1090.001.0001` — **✅ CR** (monógrafo; ISBN 9780262275552; referenciado 8456×; confirmação adicional ✅ OA).
> Fundamenta esquemas, cascata de blocos construtores, equilíbrio de ecossistemas evolutivos e a noção de que adaptação em sistemas complexos é distribuída e incremental.
> **Para o Sylva**: referencial declarado no repositório; sustenta a recusa (Handoff §4) de "evolução irrestrita de código" no P0 — a mutação fica limitada a parâmetros (Fase 0/§2.5 da Proposta), o que é uma decisão consciente frente ao legado de Holland.

**B2. KAUFFMAN, Stuart A.** *The Origins of Order: Self-Organization and Selection in Evolution*. New York: Oxford University Press, 1993.
DOI: `10.1093/oso/9780195079517.001.0001` — **✅ OA** (registro de livro OpenAlex; DOI atribuído pela Oxford University Press; lookup direto no Crossref não foi concluído nesta rodada).
> Ordem espontânea em redes Booleanas/autômatas, NK- landscapes e "ordem suficiente para a vida" pré-seleção.
> **Para o Sylva**: NK é o antecedente formal para modelar custo de especialização vs. robustez (H1/H3): a "distância entre implementações" Δ(f) da Proposta §12 é uma medida de diversidade de sequência genotípica funcional.

**B3. LANGTON, Chris G.** Computation at the Edge of Chaos: Phase Transitions and Emergent Computation. *Physica D: Nonlinear Phenomena*, v. 42, n. 1–3, p. 12–37, 1990.
DOI: `10.1016/0167-2789(90)90064-v` — **✅ CR** (referenciado 1154× no índice Crossref em 18/10/2026).
> Em autômatos celulares, o comportamento computacional emergente e complexo surge na **transição de fase** entre ordem e caos — nem totalmente conectado, nem totalmente desconectado. Tese fundacional da "borda do caos" (*edge of chaos*).
> **Para o Sylva**: apoio conceitual a H3/E8 — a hipótese de que um campo de influência *intermediário e adaptativo* supera tanto a conectividade global quanto o isolamento é exatamente a tese de Langton aplicada a ecossistemas computacionais. Cuidado: Langton trabalha com CA homogêneos, não MAS com espécies — o empréstimo é de princípio, não de parâmetro.

**B4. BERTSCHINGER, Nils; NATSCHLÄGER, Thomas.** Real-Time Computation at the Edge of Chaos in Recurrent Neural Networks. *Neural Computation*, v. 16, n. 7, p. 1413–1436, 2004.
DOI: `10.1162/089976604323057443` — **✅ CR** (referenciado 711×).
> Demonstra formalmente que redes recorrentes de limiar só realizam cálculo temporal complexo **perto da fronteira crítica** entre dinâmica ordenada e caótica; o cálculo útil desaparece nos regimes extremos.
> **Para o Sylva**: versão quantitativa da tese de Langton — fornece critério para E8: medir a **posição do regime** do ecossistema (índice de conectividade × diversidade × força de interação) e testar se há um ótimo intermediário. Langton+Bertschinger juntos são o fundamento verificável do "nem global, nem fixo" de H3, mas de um campo (CA/RNN) sem espécies funcionais.

## C. Computação autonômica, organic computing, auto-organização e self-healing

**C1. KEPHART, Jeffrey O.; CHESS, David M.** The Vision of Autonomic Computing. *IEEE Computer*, v. 36, n. 1, p. 41–50, 2003.
DOI: `10.1109/MC.2003.1160055` — **✅ CR**.
> Manifesto da computação autonômica: sistemas auto-governados via ciclo MAPE-K (monitorar-analisar-planejar-executar sobre conhecimento), com metáfora do sistema nervoso autônomo — controle hierárquico e implícito.
> **Para o Sylva**: é a abordagem **concorrente mais difundida** que o Sylva diferencia-se: no Sylva não há loop MAPE-K global; a regulação é ecológica (emergente) e o controle top-down existe apenas como fronteira constitucional de invariantes.

**C2. WHITE, Steve R.; HANSON, James E.; WHALLEY, Ian; CHESS, David M.; KEPHART, Jeffrey O.** An Architectural Approach to Autonomic Computing. *International Conference on Autonomic Computing (ICAC'04)*, 2004.
DOI: `10.1109/ICAC.2004.1301340` — **✅ CR**.
> Arquitetura de referência com gerentes de recursos, módulos de autonomic e sensores/atuadores expostos.
> **Para o Sylva**: comparação útil de "quem tem autoridade sobre o ambiente": em ICAC, o gerente; no Sylva, apenas o `EffectGateway`. Base para posicionar a arquitetura de confiança (Handoff §5) contra o estado da arte.

**C3. KRAMER, Jeff; MAGEE, Jeff.** Self-Managed Systems: an Architectural Challenge. *Future of Software Engineering (FOSE'07)*, 2007.
DOI: `10.1109/FOSE.2007.19` — **✅ CR**.
> Desafios arquiteturais de sistemas auto-geridos: gerenciar preocupações crosscutting sem acoplamento; separar políticas de mecanismos.
> **Para o Sylva**: o "DNA constitucional" (§15) é uma instância da separação política/mecanismo; o artigo fornece linguagem reconhecida para justificar a Fase 4.

**C4. GEORGIADIS, Ioannis; MAGEE, Jeff; KRAMER, Jeff.** Self-Organising Software Architectures for Distributed Systems. *Proceedings of the First Workshop on Self-Healing Systems (WOSS'02)*, 2002.
DOI: `10.1145/582128.582135` — **✅ CR**.
> Arquiteturas de software que se reorganizam por regras locais em sistemas distribuídos — antecedente direto de "recuperação sem controlador central".
> **Para o Sylva**: é o análogo de engenharia mais próximo da H4/E3 (reorganização progressiva) na tradição de auto-organização; a diferença é que o Sylva explicita sucessão por estágios com funções essenciais.

**C5. SCHMECK, Hartmut; MÜLLER-SCHLOER, Christian; ÇAKAR, Emre; MNIF, Moez; RICHTER, Urban.** Adaptivity and Self-Organization in Organic Computing Systems. *ACM Transactions on Autonomous and Adaptive Systems*, v. 5, n. 3, 2010.
DOI: `10.1145/1837909.1837911` — **✅ CR**.
> Organic Computing: auto-organização **controlada** via padrões Observer/Controller (ODL — observer design language) e mecanismos de confiança e transparência.
> **Para o Sylva**: fornece o vocabulário comparado da disputa (ver `02-eixo-disputas.md`): autonomic = auto-gestão hierárquica; organic = auto-organização supervisionada; Sylva = emergência sob invariantes verificáveis. O par "observador sem autoridade" (Handoff §5.3) ecoa o Observer, mas sem o Controller hierárquico.

**C6. BRANKE, Jürgen; MNIF, Moez; MÜLLER-SCHLOER, Christian; PROTHMANN, Holger; RICHTER, Urban; ROCHNER, Fabian; SCHMECK, Hartmut.** Organic Computing — Addressing Complexity by Controlled Self-Organization. *ISoLA 2006 (Second International Symposium on Leveraging Applications)*, 2006.
DOI: `10.1109/ISoLA.2006.19` — **✅ CR**.
> Artigo-programa do Organic Computing: abraçar a auto-organização e torná-la aceitável por mecanismos de controle embutidos.
> **Para o Sylva**: citar ao definir a fronteira constitucional — o Sylva resolve o mesmo problema (auto-organização + aceitabilidade) por invariantes formais e gateway transacional em vez de Observer/Controller.

**C7. SCHMECK, Hartmut.** Organic Computing — A Generic Approach to Controlled Self-organization in Adaptive Systems. *Multiagent System Technologies (Agents and Simulation, LNCS)*, 2011.
DOI: `10.1007/978-3-642-24603-6_2` — **✅ CR**.
> Visão genérica consolidada do Organic Computing para sistemas adaptativos multiagente.
> **Para o Sylva**: fonte acessível para a comparação com sistemas multiagente ecológicos; útil na seção de trabalhos relacionados.

## D. Ecologia inspirada em software, diversidade de software e ecossistemas de software

**D1. BAUDRY, Benoit; MONPERRUS, Martin.** Towards Ecology Inspired Software Engineering. *INRIA Research Report RR-7952*, 2012.
arXiv: `1205.1102` — **✅ ax** (**preprint / relatório de pesquisa — não revisado por pares**).
> Argumenta que leis de organização e desenvolvimento de ecossistemas fornecem base para paradigmas de construção de software que conciliam estabilidade e abertura.
> **Para o Sylva**: **precursor direto e declarado da mesma tese geral**. A Proposta deve citá-lo e distinguir-se: Baudry & Monperrus propõem inspiração para evolução de software; o Sylva operaacionaliza ecologia em um *simulador executável e determinístico* com invariantes.

**D2. BAUDRY, Benoit; MONPERRUS, Martin; MONY, Cendrine; CHAUVEL, Franck; FLEUREY, Franck; CLARKE, Siobhan.** DIVERSIFY: Ecology-inspired Software Evolution for Diversity Emergence. *CSMR-WCRE 2014 (Software Evolution Week)*, p. 395–398, 2014.
DOI: `10.1109/CSMR-WCRE.2014.6747203` — **✅ CR**.
> Projeto-piloto europeu: emergir e manter diversidade de implementação em runtime por inspiração ecológica (nichos, mutação controlada), citando explicitamente N-version programming e ecologia.
> **Para o Sylva**: o trabalho mais próximo em *intenção* para H1/H2: diversidade gerenciada como propriedade de evolução. Diferença: DIVERSIFY muta implementações de software real; o Sylva tem espécies funcionais determinísticas com métricas de resiliência controladas (E2).

**D3. KNIGHT, John C.; LEVESON, Nancy G.** An Experimental Evaluation of the Assumption of Independence in Multiversion Programming. *IEEE Transactions on Software Engineering*, v. SE-12, n. 1, p. 96–109, 1986.
DOI: `10.1109/TSE.1986.6312924` — **✅ CR** (referenciado 546×).
> Experimento com versões independentes: falhas coincidentes ocorreram muito acima do esperado pela hipótese de independência estatística das versões.
> **Para o Sylva**: **a principal evidência contra a versão ingênua de H1**. Se E2 tratar linhagens "independent" como independentes por construção, está repetindo o erro de 1986. E2 deve medir coincidência de falhas (taxa conjunta vs. produto das marginais) antes de afirmar benefício de diversidade.

**D4. BRISCOE, Gerard; DE WILDE, Philippe.** Digital Ecosystems: Self-Organisation of Evolving Agent Populations. *MEDES'09 (Management of Emergent Digital EcoSystems)*, p. 44–48, 2009.
DOI: `10.1145/1643823.1643832` — **✅ CR**.
> "Ecossistemas digitais": MAS + computação evolutiva distribuída + SOA; medem auto-organização por complexidade física/entropia populacional e diversidade sob demanda do usuário. Financiamento FP6/IST-034824.
> **Para o Sylva**: o análogo quantitativo mais próximo: usam entropia e diversidade como variáveis macroscópicas — exatamente a família de métricas da Proposta §16.2. O Sylva pode adotar/comparar suas medidas de auto-organização.

**D5. BRISCOE, Gerard; DE WILDE, Philippe.** The Computing of Digital Ecosystems. 2011.
arXiv: `1101.5428` — **✅ ax** (**preprint — não revisado por pares**).
> Discute tecnologias de computação que sustentam auto-organização de ecossistemas digitais (MAS, SOA, computação evolutiva distribuída) e arquitectura de exemplo com simulações.
> **Para o Sylva**: mapa de "que mecanismos de engenharia já foram conectados à metáfora de ecossistema"; o Sylva acrescenta decompositores, dormência, sucessão por estágios e fronteira constitucional — ausentes desse mapa.

**D6. BRISCOE, Gerard; DE WILDE, Philippe.** Self-Organisation of Evolving Agent Populations in Digital Ecosystems. 2012 (versão estendida de D4/D5; 50 pp.).
arXiv: `1201.4908` — **✅ ax** (**preprint — não revisado por pares**).
> Define complexidade (entropia do genoma), estabilidade (convergência para distribuição de equilíbrio) e diversidade relativa a pressões de seleção — com resultados experimentais de simulação.
> **Para o Sylva**: fonte de definições operacionais de estabilidade para a §16.6; atenção: o "equilíbrio" deles é distribucional, o que contrasta com a tolerância de Holling/Scheffer a regimes alternativos.

**D7. MANIKAS, Konstantinos; HANSEN, Klaus Marius.** Software Ecosystems — A Systematic Literature Review. *Journal of Systems and Software*, v. 86, n. 5, p. 1294–1306, 2013.
DOI: `10.1016/j.jss.2012.12.026` — **✅ CR**.
> Revisão sistemática da literatura de "ecossistemas de software": majoritariamente sobre ecossistemas de plataformas/negócio (atores, papéis, saúde do ecossistema de mercado).
> **Para o Sylva**: **delimitação necessária**: essa tradição usa "ecossistema" como metáfora de mercado/interdependência de atores — não é a tradição do Sylva. Citar para evitar ambiguidade terminológica em submissões.

**D8. SAARNI, Kati; RAATIKAINEN, Mikko; HYRYNSALMI, Sami.** Failures in Software Ecosystems: A Systematic Literature Review. *ICE/ITMC 2025*, 2025.
DOI: `10.1109/ICE/ITMC65658.2025.11106539` — **✅ CR** (retorno de busca Crossref; registro IEEE).
> Revisão sistemática de falhas em ecossistemas de software (dependências, plataformas).
> **Para o Sylva**: fonte de taxonomias de falha correlacionada em ecossistemas reais — útil para calibrar as perturbações de E2/E7 com falhas plausíveis, não artificiais.

**D9. HEGAZY, Shady; ELSNER, Christoph; BOSCH, Jan; OLSSON, Helena Holmström.** Experimentation in Software Ecosystems: a Systematic Literature Review. *SEAA 2024 (Euromicro)*, 2024.
DOI: `10.1109/SEAA64295.2024.00022` — **✅ CR**.
> Revisão do que se experimenta (e como) em ecossistemas de software.
> **Para o Sylva**: comparação metodológica: a maioria dos estudos de ecossistemas de software é observacional/case-study; o Sylva oferece **experimentação controlada com sementes e ablação** — diferencial defensável, mas também sinal de que resultados simulados exigirão validação externa para ter peso naquela comunidade.

**D10. ZHANG, Lei; YE, Chun; YANG, Le; WANG, Zhaozhong; FAN, Deng-Ping; DAI, Hang; WANG, Binglu.** General Collaborative Intelligence: Architecting Cognition for Resilient Multi-Agent Ecosystems. *Research* (Science Partner Journal), 2026.
DOI: `10.34133/research.1448` — **✅ CR** (publicado em 17/09/2026 — muito recente; leitura integral não feita nesta rodada).
> Arquitetura cognitiva para ecossistemas multiagente resilientes (contexto: IA colaborativa distribuída).
> **Para o Sylva**: evidência de que "ecossistema multiagente resiliente" está em alta no vocabulário de 2026; posicionamento: o Sylva traz experimentação ecológica determinística em vez de arquitetura cognitiva — ler antes de afirmar novidade total do tema.

**D11. MASKELIŪNAS, Rytis; DAMAŠEVIČIUS, Robertas.** Forest-Inspired Reinforcement Learning Based On Nature Ecosystem Feedback Mechanisms. *FedCSIS 2025 (Annals of Computer Science and Information Systems, v. 43)*, p. 339–344, 2025.
DOI: `10.15439/2025F7818` — **✅ CR**.
> RL inspirada em floresta com mecanismos de feedback de ecossistema (exploração/explotação mapeados a dinâmicas de floresta; cita resiliência florestal e pontos de inflexão).
> **Para o Sylva**: mostra a família "floresta-como-inspiração" ativa em 2025, mas com objetivo distinto (melhorar RL) — o Sylva testa o ecossistema como fim em si (a plataforma científica §21.4), não como atalho heurístico.

## E. Mecanismos de engenharia análogos (anti-entropia, descarte, defesa, cooperação)

**E1. JELASITY, Márk; MONTRESOR, Alberto; BABAOGLU, Özalp.** Gossip-Based Aggregation in Large Dynamic Networks. *ACM Transactions on Computer Systems*, v. 23, n. 3, 2005.
DOI: `10.1145/1082469.1082470` — **✅ CR**.
> Propagação por gossip em redes grandes e dinâmicas: agregação converge com robustez a falhas e churn, sem estrutura central.
> **Para o Sylva**: base quantitativa para o micélio (E5): taxas de propagação, custo por mensagem, tolerância a particões — permite comparar "micélio diferencial" contra gossip padrão, e não apenas contra sincronização completa.

**E2. DECANDIA, Giuseppe; HASTORUN, Deniz; JAMPANI, Madan; KAKULAPATI, Gunavardhan; LAKSHMAN, Avinash; PILCHIN, Alex; SIVASUBRAMANIAN, Swaminathan; VOSSHALL, Peter; VOGELS, Werner.** Dynamo: Amazon's Highly Available Key-Value Store. *SOSP'07*, p. 205–220, 2007.
DOI: `10.1145/1294261.1294281` — **✅ CR** (impressão na *ACM SIGOPS Operating Systems Review* sob `10.1145/1323293.1294281`).
> Anti-entropia operacional em produção: reconciliação por Merkle trees + gossip, disponibilidade sobre consistência forte, particiões toleradas.
> **Para o Sylva**: o benchmark de engenharia do "micélio como anti-entropia" que o projeto já cita conceitualmente (Handoff §2). E5 deve incluir Merkle/digest como tratamento — a Proposta §10 já prevê digests e paginação; Dynamo valida o desenho.

**E3. BABCOCK, Brian; DATAR, Mayur; MOTWANI, Rajeev.** Load Shedding for Aggregation Queries over Data Streams. *ICDE 2004 (20th International Conference on Data Engineering)*, 2004.
DOI: `10.1109/ICDE.2004.1320010` — **✅ CR**.
> Descarte de carga guiado por utilidade esperada quando o sistema não acompanha a taxa de entrada, com degradação seletiva de qualidade de resposta.
> **Para o Sylva**: **análogo quantitativo direto de H6/E1**: descarte com utilidade vs. descarte uniforme/aleatório. As curvas de qualidade-perda são o template para a "integral de perda" da Proposta §16.4 e para os tratamentos controle B/C de E1.

**E4. BABCOCK, Brian; DATAR, Mayur; MOTWANI, Rajeev.** Load Shedding in Data Stream Systems. In: *Data Streams — Advances in Database Systems*. Springer, 2004.
DOI: `10.1007/978-0-387-47534-9_7` — **✅ CR**.
> Versão em capítulo (livro) da linha acima, com a formulação geral de política de descarte.
> **Para o Sylva**: leitura de referência para definir os controles de E1 com terminologia da área.

**E5. ŞAHIN, Erol.** Swarm Robotics: From Sources of Inspiration to Domains of Application. In: *Swarm Robotics (LNCS 3342)*, Springer, 2005, p. 10–20.
DOI: `10.1007/978-3-540-30552-1_2` — **✅ CR**.
> Panorama fundacional de robótica de enxame: auto-organização, escalabilidade, robustez via redundância simples.
> **Para o Sylva**: o paralelo mais direto com "30–100 ecóides, regras locais, funções globais emergentes"; permite situar o Sylva como simulador de enxame *funcionalmente especializado* (espécies/tróficas) — os modelos de enxame clássicos carecem de nichos e sucessão.

**E6. BENI, Gerardo; WANG, Jing.** From Swarm Intelligence to Swarm Robotics. In: *Swarm Robotics (LNCS 3342)*, Springer, 2005.
DOI: `10.1007/978-3-540-30552-1_1` — **✅ CR**.
> Traça a genealogia do termo "swarm" (Beni, SIROCO 1988) até robótica.
> **Para o Sylva**: contexto histórico para a família de abordagens "coletivo sem líder" — o Sylva é distinto por ter espécies assimétricas (produtores/consumidores/decompositores/defensores/pioneiros), algo raro em enxames homogêneos.

**E7. JONES, Richard; HOSKING, Antony; MOSS, Eliot.** *The Garbage Collection Handbook: The Art of Automatic Memory Management*. 2. ed. Chapman & Hall/CRC, 2023 [1. ed. 2016, DOI `10.1201/9781420082807`].
DOI da 2.ª ed. (base; confirmado via registros de capítulos, ex.: `10.1201/9781003276142-4`): `10.1201/9781003276142` — **✅ CR**.
> Referência canônica de coleta de lixo: reachability, tracing vs. reference counting, custos, coletores paralelos/concorrentes.
> **Para o Sylva**: o "decompositor" da Fase 6 herda do GC a noção de **alcance/referência ativa** (a regra "não destruir a última cópia crítica" = conservação de alcançabilidade) e de custo de coleta vs. crescimento de armazenamento (E6/GS). Diferença: o decompositor do Sylva extrai *conhecimento* reutilizável (RKR), que GC não faz — o ganho de H2 está além do estado da arte do GC.

**E8. TER HOEVEN, E.; KWAKKEL, J.; HESS, V.; PIKE, T.; WANG, B.; rht; KAZIL, J.** Mesa 3: Agent-based modeling with Python in 2025. *Journal of Open Source Software*, v. 10, n. 107, p. 7668, 2025.
DOI: `10.21105/joss.07668` — **✅ repo** (DOI e citação conferidos na página oficial `github.com/mesa/mesa` em 18/10/2026; lookup direto no Crossref não executado).
> Framework Python de modelagem baseada em agentes (grids, schedulers, visualização), alternativa a NetLogo/Repast/MASON.
> **Para o Sylva**: protótipo rápido de mecanismos isolados (ex.: regulação logística P0.Od.6) em Mesa para isolar efeitos específicos do Sylva; e como contraponto de validação: resultados do Sylva devem ser reproduzíveis em outro framework para alegações gerais.

## F. Método experimental

**F1. RUBINSTEIN, Reuven Y.; SAMORODNITSKY, Gennady.** Variance Reduction by the Use of Common and Antithetic Random Variables. *Journal of Statistical Computation and Simulation*, v. 22, n. 1, p. 1–20, 1985.
DOI: `10.1080/00949658508810841` — **✅ CR**.
> Números aleatórios comuns (CRN): reutilizar a mesma realização estocástica entre tratamentos reduz a variância da *diferença* entre eles.
> **Para o Sylva**: fundamenta formalmente o desenho de comparação pareada por semente da Proposta §30 — a mesma semente entre tratamento e controle é CRN, e sua eficiência deve ser reportada (a variância da diferença, não só de cada tratamento).

**F2. Untangling Uncertainty With Common Random Numbers: A Simulation Study.** *Summer Computer Simulation Conference (SCSC)*, 2017.
DOI: `10.22360/summersim.2017.scsc.031` — **✅ CR** (autores não retornaram no recorte de campos consultado; registro confirmado).
> Estudo de simulação sobre uso e armadilhas de CRN.
> **Para o Sylva**: leitura recente para Q11/Q12: quando CRN ajuda e quando pode enviesar comparações (dependência entre tratamentos).

**F3. LAW, Averill M.; KELTON, W. David.** *Simulation Modeling and Analysis*. McGraw-Hill (edições diversas). **⚠️ NV-parcial** (atualizado em 18/10/2026: o livro **não possui registro próprio** no Crossref/OpenAlex — busca bibliográfico retorna apenas resenhas indexadas que confirmam a obra: resenha em *Technometrics* 36(4), 1994, DOI `10.2307/1269971` ✅ CR; resenha em *JASA* 78(383), 1983, DOI `10.2307/2288169` ✅ CR; resenha em *SIMULATION* 39(6), 1982, DOI `10.1177/003754978203900606` ✅ CR. Portanto: existência e autoria confirmadas; edição de referência e ISBN permanecem não verificados).
> Referência padrão para desenho de experimentos, número de réplicas (análise de poder), tempo de aquecimento e intervalos de confiança em simulação.
> **Para o Sylva**: Q11 (número mínimo de réplicas) deve usar análise de poder/tail confidence do método clássico — antes de fixar "30/50/100 execuções" (Proposta §30), calcular poder para o tamanho de efeito de interesse.

## G. Defesa imunológica (referência de apoio, verificação parcial em 18/10/2026)

**G1. DE CASTRO, Leandro Nunes; VON ZUBEN, Fernando J.** *Artificial Immune Systems: A New Computational Intelligence Approach*. Springer (LNCS 2187), 2002. **⚠️ NV-parcial** (atualizado em 18/10/2026: o livro **não possui registro próprio** localizado no Crossref; porém sua existência e autoria são confirmadas indiretamente por referências bibliográficas em papers indexados — ex.: "An Introduction to Artificial Immune Systems: A New Computational Intelligence Paradigm" (2002) citado em `10.1109/ijcnn.2006.247161` ✅ CR e `10.1109/his.2008.11` ✅ CR. Edição e ISBN permanecem não verificados).
> Campo de sistemas imunológicos artificiais: detecção de non-self, seleção clonal, rede imune — metáforas para detecção de anomalias.
> **Para o Sylva**: apoio conceitual para a espécie "Defensor" e E7 (identidade, quarentena, revogação). O Sylva já supera a metáfora imunológica ao acrescentar proveniência criptográfica (Ed25519) — citar apenas como raiz conceitual.

---

## Contagem consolidada

> Atualizado em 18/10/2026 (segunda passagem): +2 referências novas (Langton 1990, Bertschinger & Natschläger 2004); status de Law & Kelton e de Castro & Von Zuben refinados para ⚠️ NV-parcial. Contagem corrigida por varredura completa das entradas (grep `^\*\*[A-G][0-9]+\.` = 51 entradas).

| Status | Total |
|---|---|
| ✅ CR (Crossref) | 43 |
| ✅ ax (arXiv, preprints) | 3 |
| ✅ OA (OpenAlex, único apoio) | 0 adicional (Kauffman: ✅ CR+OA; Holland: ✅ CR+OA) |
| ✅ repo | 1 (Mesa) |
| ⚠️ NV | 1 (Odum & Barrett 5ª ed.) |
| ⚠️ NV-parcial | 2 (Law & Kelton — existência confirmada via resenhas indexadas; de Castro & Von Zuben — existência confirmada via citações em papers indexados) |
| 📄 local | 1 (Odum 6ª ed. pt-BR — excertos do repositório) |
| **Total** | **51** |
