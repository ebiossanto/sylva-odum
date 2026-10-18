# Eixo C — Cruzamentos promissores entre campos

> Documento da revisão bibliográfica profunda (Sylva P0). **Data da campanha de verificação: 18/10/2026.**
> Este documento identifica onde o Sylva pode **importar resultados** de campos verificados
> (ecologia de sistemas, fault tolerance, computação distribuída, ecologia de software) e
> onde pode **exportar descobertas**. **Diagnóstico cético** (aplicado em todo o eixo):
> cruzamento promissor identificado por analogia não é contribuição — é hipótese de trabalho.
> Cada item abaixo traz o que o Sylva **pode legitimamente tomar emprestado** (mecanismo,
> métrica, resultado) e o que **não pode** (conclusão sem análogo verificado). A regra adotada:
> empréstimo legítimo só quando o mecanismo é operacionalmente comparável; caso contrário,
> a ponte é explicitamente marcada como analogia não testada.

---

## C1. Teoria de bifurcação lenta-rápida → separação de escalas do Sylva (H5, E5)

**A ponte.** Rinaldi & Scheffer (2000) mostram que modelos ecológicos com processos lentos e
rápidos exibem bifurcações e comportamentos contra-intuitivos [✅ CR `10.1007/s100210000045`].
O Sylva separa o ciclo rápido (nutrientes/folhas) do micélio lento (reorganização) — H5.
O empréstimo legítimo: a **teoria** (separação de escalas altera estabilidade e converge
por caminhos distintos). O não-empréstimo: os **parâmetros específicos** de bifurcação de
Rinaldi são de lagos e populações — não transferíveis quantitativamente.

**Ação derivada.** E5 deve medir **espectro de oscilação** e caminho de convergência, não só
tempo — a teoria prevê caminhos distintos para perturbações em cada escala. Publicar E5 com
essa leitura coloca o Sylva como instância computacional empírica da teoria, o que é um
cruzamento legítimo e citável.

---

## C2. Gossip epidêmico e Dynamo → mecanismos do micélio (H5, H2)

**A ponte.** Jelasity et al. (2005) formalizam broadcast/gossip epidêmico com convergência
probabilística [✅ CR `10.1145/1082469.1082470`]; Dynamo (DeCandia et al. 2007) implementa
reconciliação eventual com anti-entropia e "sementes" de estado [✅ CR `10.1145/1294261.1294281`].
O micélio Sylva (propagação lenta de reconciliação) é operacionalmente comparável a
anti-entropia com sementes — aqui o empréstimo é de **mecanismo**, não só de analogia.

**Ação derivada.** (i) O micélio pode e deve ser implementado sobre gossip/anti-entropia
verificados, não sobre protocolo ad hoc — reduz risco de engenharia e aumenta citabilidade.
(ii) A contribuição do Sylva não é o mecanismo (Dynamo já existe) e sim a **função de
utilidade ecológica** do mecanismo (ciclos fechados, P/R) — Dynamo não otimiza ecologia,
otimiza disponibilidade. Declarar isso evita a crítica "reinventar Dynamo com nomes de plantas".

---

## C3. Load shedding utilitário → descarte adaptativo de folhas (H6, E1)

**A ponte.** Babcock et al. (2004) tratam load shedding em sistemas transacionais como
otimização sob restrição [✅ CR `10.1109/ICDE.2004.1320010`; ✅ CR `10.1007/978-0-387-47534-9_7`]:
quando o sistema satura, descartar trabalho não-crítico preserva o crítico. H6 (folhas descartáveis
preservam funções críticas) é análogo quantitativo **forte** — a integral de perda Sylva
 corresponde ao custo do shedding, e "funções críticas preservadas" corresponde ao SLA
transacional.

**Ação derivada.** E1 pode ser comparado diretamente a políticas de shedding uniformes
(versão ecológica vs. versão convencional). Este é o cruzamento mais **publicável** de todos:
tem métrica comum (integral de perda), política concorrente verificada e resultado esperado
não trivial (quando shedding ecológico perde? — sob falhas correlacionadas, talvez).
A citação de Babcock é obrigatória em E1; a hipótese H6 deve ser formulada como generalização
ecológica do resultado de Babcock, não como descoberta isolada.

---

## C4. NVP/fault injection e a métrica de independência que E2 precisa (H1, E1, E2)

**A ponte.** A tradição de diverse redundancy e fault injection (Knight & Leveson 1986
[✅ CR `10.1109/TSE.1986.6312924`]) fornece a **métrica** que falta a H1: correlação de falhas
entre variantes. E2 (diversidade vs. monoculture) só é interpretável com essa métrica —
o que a literatura de NVP já mede para versões de software, o Sylva pode medir para espécies.

**Ação derivada.** Instrumentar E2 com: matriz de correlação de falhas por espécie, taxa de
falha simultânea, e teste de independência estatística. Isso converte E2 de "diversidade parece
melhor" em resultado comparável a décadas de literatura de NVP — e expõe H1 ao mesmo tipo de
refutação que a literatura já aplicou. **Cruzzamento de maior valor metodológico**.

---

## C5. Ecologia de mudança climática → experimentos de regime prolongado (E9, Q7)

**A ponte.** Zhang et al. (2026) modelam mudança climática em ecossistemas reais com
métricas de composição e resiliência [✅ CR `10.34133/research.1448`]; Maskeliūnas et al. (2025)
tratam fenologia e adaptação [✅ CR `10.15439/2025F7818`]. E9 (mudança climática Sylva) pode
importar **protocolos**: rampa de perturbação, métricas de composição, critérios de extinção.

**Ação derivada.** Seguir o protocolo de rampa da ecologia de mudança climática (não inventar
rampa própria) e reportar as mesmas métricas de composição — permite que um ecologista
reconheça o experimento. Cuidado: os trabalhos citados usam dados de campo; o Sylva é
simulação — a comparação é de **protocolo**, não de resultado.

---

## C6. Ecologia de software → onde o Sylva NÃO pode entrar (Manikas & Hansen; Mesa; NetLogo)

**A ponte negativa.** A revisão de Manikas & Hansen (2013) mostra campo fragmentado e sem
modelo operacional comum [✅ CR `10.1016/j.jss.2012.12.026`]. Plataformas como Mesa (✅ repo
`github.com/mesa/mesa`, JOSS `10.21105/joss.07668`), NetLogo (⚠️ NV), Repast (⚠️ NV), GAMA
(⚠️ NV) cobrem ABM ecológico, não ecossistemas de software com invariância criptográfica.

**Ação derivada.** Posicionar o Sylva **fora** da ecologia de software tradicional (que estuda
comunidades de desenvolvedores/módulos) e **dentro** de ecologia computacional aplicada a
sistemas distribuídos — a linha Manikas & Hansen é advertência terminológica, não casa-mãe.
Ferramentas ABM (Mesa/NetLogo) são concorrentes de simulação, mas não têm determinismo
reprodutível por semente + fronteira de invariantes — essa é a diferenciação verificável.

---

## C7. Borda do caos → calibração de conectividade das copas (H3, E8)

**A ponte.** Langton (1990) e Bertschinger & Natschläger (2004) estabelecem que sistemas computacionais exibem cálculo complexo **apenas perto da fronteira** entre ordem e caos — nem totalmente conectados, nem desconectados [✅ CR `10.1016/0167-2789(90)90064-v`; ✅ CR `10.1162/089976604323057443`]. As copas adaptativas do Sylva são exatamente um mecanismo de conectividade variável: ρi(t) cresce com demanda e encolhe com custo/sobreposição. A previsão falsificável: existe uma **faixa intermediária de conectividade** onde produtividade × diversidade × estabilidade são simultaneamente maximizadas.

**Ação derivada.** E8 deve incluir uma varredura de conectividade (global → adaptativa → raio fixo → desconectado) e medir a posição do regime — não apenas sobreposição e latência, mas também variância populacional e taxa de reorganização. Se houver um ótimo intermediário, H3 é confirmada quantitativamente; se a conectividade global dominar em todos os regimes, H3 é refutada. **Risco**: a "borda do caos" em CA/RNN homogêneos não garante ótimo intermediário em MAS com espécies — o resultado pode ser monotônico (sempre mais conectividade é melhor, ou sempre pior), o que refutaria a previsão de Langton no contexto Sylva.

---

## C8. Síntese dos cruzamentos

| Cruzamento | Fonte verificada | Empréstimo legítimo | Risco de analogia falsa |
|---|---|---|---|
| C1 bifurcação lenta-rápida | Rinaldi & Scheffer 2000 | teoria de estabilidade | parâmetros não transferíveis |
| C2 gossip/Dynamo | Jelasity 2005; Dynamo 2007 | mecanismo de reconciliação | "reinventar Dynamo" |
| C3 load shedding | Babcock et al. 2004 | política + métrica (integral de perda) | baixo — comparabilidade direta |
| C4 NVP/métrica de independência | Knight & Leveson 1986 | métrica de correlação de falhas | baixo — é a métrica que falta |
| C5 climática | Zhang 2026; Maskeliūnas 2025 | protocolo de rampa e métricas | comparação de protocolo, não resultado |
| C6 ecologia de software | Manikas & Hansen 2013; Mesa | posicionamento negativo | campo fragmentado — não herdar jargão |
| C7 borda do caos | Langton 1990; Bertschinger & Natschläger 2004 | princípio de conectividade ótima intermediária | resultado pode ser monotônico em MAS com espécies |

**Aviso do eixo**: os cruzamentos C3 e C4 são os mais maduros (métricas verificadas dos dois
lados); C1 e C5 são os mais frágeis (teoria/protocolo sem análogo quantitativo fechado). O
Sylva deve publicar na ordem C3 → C4 → C2 → C1/C5, e tratar C6 como decisão de
posicionamento, não como resultado.
