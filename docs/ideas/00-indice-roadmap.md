# Índice e Roadmap — Hipóteses Falsificáveis Sylva P0

> **Projeto:** Sylva P0 — simulador determinístico de ecossistema computacional (Rust).
> **Data:** 18/10/2026.
> **Estado atual:** Fases 0–3 implementadas (mundo, regiões, solos, ecóides, espécies, tarefas); 75 testes passando.
> **Próximos passos naturais:** Fase 4 (fronteira constitucional) ou P0.Od.5 (zona ótima de tolerância — pronto para implementar).

---

## Documentos

| Arquivo | Bloco temático | Hipóteses |
|---|---|---|
| `01-regeneracao-e-sucessao.md` | Sucessão, recuperação, efeito de bordadura | H4, H4b, H4c |
| `02-diversidade-resiliencia.md` | Diversidade funcional, resiliência, independência de falhas | H1 restrita, H1b |
| `03-copas-e-limites.md` | Copas adaptativas, borda do caos, conectividade | H3, H3b |
| `04-metabolismo-e-maturidade.md` | P/R, ciclos fechados, tolerância ótima | H2, H7, P0.Od.1, P0.Od.5 |
| `05-pendencias.md` | Escalas temporais, descarte, histerese | H5, H6, H9 |

---

## Roadmap — Ordem por custo decrescente de informação

> Princípio: **o que mata mais hipóteses por unidade de esforço primeiro.**
> Cada etapa indica quais hipóteses são testadas, o custo estimado e o que é necessário implementar.

### Etapa 1 — P0.Od.5: Zona ótima de tolerância (1 semana)

**O quê:** Corrigir `ToleranceProfile` para incluir zona ótima e punir excesso em compute/memória (hoje só pune em energia). Implementar curva de aptidão gradual.

**Hipóteses testadas:** P0.Od.5 (zona ótima prevê extinções).

**Código:** Rust — modificação direta em `sylva-ecoid/tolerance.rs` (Fase 2 já concluída, pronto para implementar).

**Informação por esforço:** Muito alta. A correção é simples (adição de `optimal_min`/`optimal_max` por dimensão) e a hipótese é diretamente testável com E9 (varredura de condições ambientais).

**Critério de rejeição:** Se a posição da zona ótima não correlacionar com extinção sob escassez, P0.Od.5 é refutada.

---

### Etapa 2 — H5 + H6: Escalas temporais e descarte adaptativo (2 semanas)

**O quê:** Implementar Fase 5 (folhas + perturbação de vento) e Fase 7 (micélio + anti-entropia).

**Hipóteses testadas:** H5 (separação de escalas reduz oscilações), H6 (descarte adaptativo preserva funções críticas).

**Código:** Rust — novos módulos `sylva-leaf`, `sylva-mycelium`.

**Informação por esforço:** Alta. H6 tem suporte forte de Babcock et al. 2004 (load shedding), e H5 tem apoio de Rinaldi & Scheffer 2000 (bifurcação lenta-rápida) e Dynamo 2007. São as duas hipóteses com melhor razão suporte/risco.

**Critério de rejeição:**
- H5: se a amplitude de baixa frequência não reduz em ≥ 50% com separação de escalas, H5 é refutada.
- H6: se o descarte adaptativo não preserva ≥ 80% das funções críticas vs. ≤ 60% com shedding uniforme, H6 é refutada.

---

### Etapa 3 — H1 restrita: Diversidade com independência de falhas (2–3 semanas)

**O quê:** Estender E2 com matriz de correlação de falhas e taxa de falha simultânea. Implementar variante com caminhos de execução distintos (tolerâncias ativamente diferentes).

**Hipóteses testadas:** H1 restrita (diversidade reduz propagação de falhas correlacionadas quando independência é verificada), H1b (ótimo intermediário de diversidade).

**Código:** Rust — novo módulo `sylva-resilience` com métricas de correlação.

**Informação por esforço:** Alta, mas cara. A métrica de independência de falhas é o que falta para E2 ser interpretável (ver C4 em `04-eixo-cruzamentos.md`). Sem ela, E2 mede robustez do motor, não resiliência da diversidade.

**Critério de rejeição:**
- H1 restrita: se a diversidade não reduz o tempo de recuperação quando ρ < 0.3, H1 é refutada.
- H1b: se a curva de resiliência × diversidade for monotônica (não há ótimo intermediário), H1b é refutada.

---

### Etapa 4 — H4 + H8: Sucessão e efeito de bordadura (2 semanas)

**O quê:** Implementar Fase 8 (sucessão regional) e medir efeito de bordadura.

**Hipóteses testadas:** H4 (sucessão mais rápida que reconstrução monolítica), H8/efeito de bordadura (diversidade maior nas fronteiras).

**Código:** Rust — novo módulo `sylva-succession` com métricas de bordadura.

**Informação por esforço:** Alta, mas arriscada. H4 e H8 são lacunas genuínas (ver B1 e B2 em `03-eixo-lacunas.md`) — não há literatura de suporte. A carga da prova é totalmente experimental.

**Critério de rejeição:**
- H4: se T_sucessão > 0.6 × T_monolítica, H4 é refutada.
- H8: se D_fronteira < 1.3 × D_interior, H8 é refutada.

---

### Etapa 5 — H3: Copas adaptativas e borda do caos (2 semanas)

**O quê:** Implementar mecanismo de copas adaptativas e varredura de conectividade.

**Hipóteses testadas:** H3 (faixa intermediária de conectividade ótima), H3b (ótimo se desloca com densidade).

**Código:** Rust — novo módulo `sylva-crown` com varredura de ρ.

**Informação por esforço:** Média-alta. A previsão de Langton/Bertschinger é falsificável, mas o resultado pode ser monotônico em MAS com espécies (não em CA homogêneo).

**Critério de rejeição:**
- H3: se a produtividade não for maximizada em uma faixa intermediária (for monotônica), H3 é refutada.
- H3b: se a conectividade ótima não se deslocar com a densidade, H3b é refutada.

---

### Etapa 6 — H2 + H7 + P0.Od.1: Metabolismo e maturidade (2 semanas)

**O quê:** Implementar Fase 6 (decompositores) e medir P/R e fechamento de ciclos.

**Hipóteses testadas:** H2 (decompositores reduzem armazenamento), H7 (ciclos fechados aumentam com maturidade), P0.Od.1 (P/R → 1 na maturidade).

**Código:** Rust — novo módulo `sylva-decomposer` com métricas de P/R.

**Informação por esforço:** Média. H2 tem apoio parcial (GC Handbook 2023). P0.Od.1 é lacuna genuína (B3) — precisa mostrar convergência não-trivial.

**Critério de rejeição:**
- H2: se o crescimento de armazenamento com decompositores não for ≤ 50% do crescimento sem, H2 é refutada.
- H7: se o fechamento de ciclos não aumentar de < 20% para > 60% com a maturidade, H7 é refutada.
- P0.Od.1: se P/R não convergir para 1 ± 0.1 em MATURE, P0.Od.1 é refutada.

---

### Etapa 7 — H9: Limiares e histerese (2 semanas)

**O quê:** Estender E9 com varredura de amplitude e teste de histerese (subida vs. descida).

**Hipóteses testadas:** H9 (limiar de perturbação com histerese).

**Código:** Rust — extensão do motor de cenários.

**Informação por esforço:** Média. A previsão de Scheffer et al. 2001 é clara, mas o modelo Sylva pode não exibir bifurcação.

**Critério de rejeição:**
- H9: se não existir limiar W* com histerese (W** < 0.8 × W*), H9 é refutada.

---

## Resumo do roadmap

| Etapa | Esforço | Hipóteses | Risco | Suporte literário |
|---|---|---|---|---|
| 1. P0.Od.5 | 1 semana | P0.Od.5 | Baixo | Shelford (Odum) |
| 2. H5 + H6 | 2 semanas | H5, H6 | Médio | Rinaldi & Scheffer; Babcock |
| 3. H1 restrita | 2–3 semanas | H1, H1b | Alto | May 1972; Knight & Leveson |
| 4. H4 + H8 | 2 semanas | H4, H8 | Muito alto | Lacuna genuína |
| 5. H3 | 2 semanas | H3, H3b | Médio-alto | Langton; Bertschinger |
| 6. H2 + H7 + P0.Od.1 | 2 semanas | H2, H7, P0.Od.1 | Médio | GC Handbook; Odum |
| 7. H9 | 2 semanas | H9 | Médio | Scheffer; May 1977 |

**Total estimado:** ~13 semanas (3–3.5 meses) para testar todas as hipóteses.

**Ordem de publicação sugerida:** H5 + H6 primeiro (melhor razão suporte/risco), depois H1 restrita, depois H4 + H8 (novidade mais alta, mas sem rede de segurança).

---

## Hipóteses de maior valor (razão custo × informação)

1. **P0.Od.5 (zona ótima)** — 1 semana, correção simples, diretamente testável. Se a posição da zona ótima não prevê extinções, uma das premissas centrais do modelo de tolerância é questionada.

2. **H5 + H6 (escalas temporais + descarte)** — 2 semanas, duas hipóteses com suporte forte de literatura verificada. H6 é o cruzamento mais publicável (C3: Babcock et al. 2004).

3. **H1 restrita (diversidade com independência)** — 2–3 semanas, mas é o que falta para E2 ser interpretável. Sem a métrica de independência de falhas, E2 é inconclusivo. É o gargalo metodológico do projeto.
