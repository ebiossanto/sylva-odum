# Matriz lacuna × evidência × veredicto — Sylva P0

> Documento da revisão bibliográfica profunda (Sylva P0). **Data da campanha de verificação: 18/10/2026.**
> Códigos entre colchetes (ex.: [A6]) referem-se às entradas anotadas de `01-referencias-anotadas.md`.
> **Diagnóstico cético** (aplicado a toda a matriz): o veredicto mede **apoio da literatura
> verificada à premissa da questão**, não a verdade da hipótese do Sylva. "Suporta" significa
> apenas que a premissa tem lastro em fontes verificadas — nunca que o resultado experimental
> está garantido. "Aberta" significa que nenhuma fonte verificada trata a questão no recorte —
> não que a questão nunca foi tratada em lugar algum. Veredictos vêm sempre acompanhados da
> ação derivada; uma lacuna sem ação é ornamento.

## Legenda de veredictos

| Veredicto | Significado |
|---|---|
| **suporta** | literatura verificada sustenta diretamente a premissa, com mecanismo comparável |
| **suporta (parcial/qualificado)** | apoio existe, mas com restrições que a análise experimental deve incorporar |
| **aberta** | nenhuma fonte verificada localizada no recorte — a carga da prova é experimental |
| **refuta/qualifica fortemente** | literatura verificada contraria a versão ingênua da premissa |

---

## 1. Questões de pesquisa (Q1–Q12)

| # | Questão | Hipótese / Experimento | Evidência principal | Veredicto | Ação derivada |
|---|---|---|---|---|---|
| Q1 | Diversidade funcional × resiliência | H1 / E2 | [A6] May 1972; [D3] Knight & Leveson 1986; [A8] Ives & Carpenter 2007; [A1] Odum 1969 | **refuta/qualifica fortemente** | enunciar H1 restrita a falhas correlacionadas; E2 mede independência de falhas (matriz de correlação), não presume |
| Q2 | Reciclagem de resíduos × longevidade | H2, H7 / E6 | [E7] GC Handbook 2023; [A1] Odum 1969 (ciclos fechados); [A16] Ulgiati et al. 1994 | **suporta (parcial/qualificado)** | GC não extrai conhecimento reutilizável (RKR) — o ganho além do GC é a parte não coberta; E6 deve comparar contra GC clássico |
| Q3 | Campos adaptativos de influência (copas) × congestionamento | H3 / E8 | [B3] Langton 1990 (edge of chaos); [B4] Bertschinger & Natschläger 2004 (cálculo só perto da fronteira); [E5] Şahin 2005; [D4] Briscoe & De Wilde 2009 (entropia/densidade) | **suporta (parcial/qualificado)** | Langton/Bertschinger são CA/RNN homogêneos — o princípio de conectividade ótima intermediária é transferível como princípio, não como parâmetro; E8 mede posição do regime e testa se há ótimo intermediário; se a curva for monotônica, a previsão de Langton é refutada no recorte Sylva |
| Q4 | Sucessão × reconstrução monolítica | H4 / E3 | [A15] Connell & Slatyer 1977; [C4] Georgiadis et al. 2002; [A1] Odum 1969 | **aberta** | lacuna genuína (ver `03-eixo-lacunas.md` B1); E3 com replicação forte e teste dos modelos facilitação/inibição |
| Q5 | Escalas temporais rápidas-lentas × oscilações | H5 / E5 | [A10] Rinaldi & Scheffer 2000; [E1] Jelasity et al. 2005; [E2] Dynamo 2007 | **suporta** | medir espectro de oscilação e caminho de convergência, não só tempo; incluir tratamento Merkle/digest |
| Q6 | Descarte adaptativo × funções críticas | H6 / E1 | [E3] Babcock et al. 2004 (ICDE); [E4] Babcock et al. 2004 (capítulo) | **suporta** | E1 com controles uniforme/aleatório citando Babcock; integral de perda como métrica comum; procurar regimes onde shedding ecológico perde |
| Q7 | Perturbação climática de longo prazo × composição | H9 (implícita) / E9 | [A9] Scheffer et al. 2001; [A7] May 1977; [D10] Zhang et al. 2026; [D11] Maskeliūnas et al. 2025 | **suporta (parcial/qualificado)** | a literatura prevê limiares/histerese — E9 com varredura de amplitude e teste de histerese (subida vs. descida), não rampa única |
| Q8 | Granularidade ótima de tick | método / calibração | [F3] Law & Kelton ⚠️ NV; sem fonte verificada sobre resolução temporal em ABM ecológico | **aberta** | calibrar por convergência de métricas macro (estabilização de P/R e diversidade ao refinar tick) |
| Q9 | Invariantes completos sem excesso de restrição | arquitetura / todos | [C3] Kramer & Magee 2007 (política×mecanismo); [C6] Branke et al. 2006 (aceitabilidade) | **aberta** | taxa de falsos bloqueios (FB) por experimento; sem precedente verificado de fronteira constitucional análoga |
| Q10 | Custo de coordenação × diversidade mínima | método / E0 | [A6] May 1972 (conectividade custa estabilidade); [B2] Kauffman 1993 (NK: custo de especialização); [D4] Briscoe & De Wilde 2009 | **suporta (parcial/qualificado)** | modelar custo como mensagens/tick por espécie mantida; relação esperada é não-monótica (Kauffman), não linear |
| Q11 | Número mínimo de réplicas | método / E0 | [F1] Rubinstein & Samorodnitsky 1985; [F2] SCSC 2017; [F3] Law & Kelton ⚠️ NV | **suporta (parcial/qualificado)** | CRN (mesma semente) reduz variância da diferença — calcular poder com CRN antes de fixar réplicas; reportar eficiência do CRN |
| Q12 | Flutuação estatística × padrão ecológico | método / todos | [A14] Bak et al. 1987 (caudas pesadas); [F1] CRN; [F2] SCSC 2017 | **suporta (parcial/qualificado)** | distribuições de descarte podem ter cauda pesada — percentis e pior caso obrigatórios (Proposta §30), média insuficiente |

---

## 2. Itens derivados de Odum (P0.Od.1–8)

| # | Item | Questão/hipótese relacionada | Evidência principal | Veredicto | Ação derivada |
|---|---|---|---|---|---|
| P0.Od.1 | Razão P/R por região como índice de maturidade | Q2 / H7 | [A1] Odum 1969; [A3] Odum 6ª ed. 📄 local (pp. 405–406) | **suporta (parcial/qualificado)** | lacuna B3 (sem precedente computacional): mostrar convergência não-trivial e distinção de regimes; não reportar P/R sem contexto de regime |
| P0.Od.2 | Quadro 9-1 (24 atributos) → métricas Sylva | Q10 / H1 | [A3] Odum 📄 local (pp. 405–406); [A13] Reznick et al. 2002 | **suporta (parcial/qualificado)** | painel de métricas independentes, **não** eixo escalar r/K (r/K superado como lei); citar Reznick como cautela conceitual |
| P0.Od.3 | Efeito de bordadura (nova hipótese H8) | Q4 / E3 | [A3] Odum 📄 local (p. 250, ecotono); nenhuma fonte verificada em sistemas artificiais | **aberta** | lacuna genuína (B2): definir "borda" geometrica e estatisticamente antes de medir; publicar como contribuição primária |
| P0.Od.4 | Índice de dominância e predição sob tensão | Q7 / E9 | [A3] Odum 📄 local; [A9] Scheffer et al. 2001; [A7] May 1977 | **suporta (parcial/qualificado)** | dominância clássica suportada; a **predição** sob tensão é o passo não coberto — testar se dominância prediz virada antes dela ocorrer |
| P0.Od.5 | Zona ótima em tolerâncias e assimetria de stress | Q7 / E9 | [A3] Odum 📄 local (Liebig/Shelford pp. 167–175); [D10] Zhang 2026; [D11] Maskeliūnas 2025 | **suporta (parcial/qualificado)** | lacuna B4 (sem precedente computacional): variar posição da zona ótima entre espécies e mostrar predição de extinções, não só curva imposta |
| P0.Od.6 | Regulação logística densidade-dependente | Q2 / H7 | [A3] Odum 📄 local (crescimento J/S, p. 292); [A1] Odum 1969 | **suporta (parcial/qualificado)** | suporte ecológico sólido, mas verificado só localmente (livro ⚠️ NV); isolar em Mesa [E8] antes de integrar ao Sylva |
| P0.Od.7 | Razão de fechamento de ciclos | Q2 / H7 | [A1] Odum 1969 (ciclos abertos→fechados); [A16] Ulgiati et al. 1994 (contabilidade de fluxo) | **suporta (parcial/qualificado)** | métrica na linguagem do próprio Odum; definir o que conta como "fechamento" no Sylva (reuso de RKR?) antes de medir |
| P0.Od.8 | Critérios de avaliação (realismo, precisão, generalidade) | método / todos | [A3] Odum 📄 local (pp. 445–448); [F3] Law & Kelton ⚠️ NV | **suporta (parcial/qualificado)** | traduzir os três critérios a protocolos Sylva: realismo = correspondência mecanismo; precisão = CRN/poder; generalidade = reprodução em Mesa [E8] |

---

## 3. Consolidação

| Veredicto | Contagem | Ocorrências |
|---|---|---|
| **suporta** | 2 | Q5, Q6 |
| **suporta (parcial/qualificado)** | 13 | Q2, Q3, Q7, Q10, Q11, Q12, P0.Od.1, P0.Od.2, P0.Od.4, P0.Od.5, P0.Od.6, P0.Od.7, P0.Od.8 |
| **aberta** | 4 | Q4, Q8, Q9, P0.Od.3 |
| **refuta/qualifica fortemente** | 1 | Q1 |
| **Total** | 20 | |

**Leitura estratégica da matriz.**

1. **Nenhum veredicto "suporta" puro para as hipóteses centrais H1–H4**: as duas
   "suporta" plenas (Q5/H5, Q6/H6) são exatamente as hipóteses com análogo quantitativo
   verificado (Rinaldi/Scheffer+Dynamo; Babcock). Publicar H5 e H6 primeiro é a rota de
   menor risco.
2. **Q1/H1 é a única linha "refuta/qualifica fortemente"** — não é fraqueza do projeto,
   é um aviso metodológico: E2 só é informativo se medir independência de falhas.
3. **As 4 linhas "aberta" são o núcleo de novidade** (Q4, Q8, Q9, P0.Od.3): nenhuma
   tem literatura de suporte localizada — são as linhas onde o Sylva pode ser o primeiro,
   e as onde a revisão por pares será mais dura. (Q3 saiu desta categoria em 18/10/2026:
   Langton 1990 + Bertschinger & Natschläger 2004 fornecem apoio parcial ao princípio de
   conectividade ótima intermediária — ver linha Q3 na seção 1.)
4. **A concentração em "suporta (parcial/qualificado)" (13/20) é o resultado realista**:
   a literatura ecológica sustenta as premissas, mas cada transferência para software
   carrega uma restrição explícita listada na coluna "Ação derivada" — incorporar essas
   ações ao desenho experimental é o que separa replicação de contribuição.
