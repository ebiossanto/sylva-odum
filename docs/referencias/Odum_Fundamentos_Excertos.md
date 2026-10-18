# Excertos de referência — Odum, *Fundamentos de Ecologia* (6.ª ed., pt-BR)

**Fonte:** `Fundamentos_de_ecologia_odum.pdf` (raiz do repositório).
O PDF é digitalizado (820 páginas, sem camada de texto — produzido por "Acrobat Paper Capture" sobre imagens). A extração fez-se por OCR (Windows OCR pt-BR) sobre páginas renderizadas a 200 dpi com `pdftoppm`.

**Convenção de páginas:** número impresso do livro (número do PDF entre parênteses).
Mapeamento aproximado: PDF = livro + 7 (início), PDF = livro + 6 (meio), PDF = livro − 2 (fim).

Este documento consolida os enunciados que fundamentam diretamente o Sylva P0 e serve de base para revisão de conceitos e futuras fases.

---

## 1. Definição de sucessão ecológica — Cap. 9, §1, p. 403 (PDF 409)

> "O desenvolvimento do ecossistema, ou aquilo que se conhece com mais frequência por sucessão ecológica, pode definir-se em termos dos três parâmetros seguintes: (1) é um processo ordenado de desenvolvimento da comunidade que envolve alterações na estrutura específica e nos processos da comunidade com o tempo; é razoavelmente dirigido e, portanto, previsível. (2) Resulta da modificação do ambiente físico pela comunidade; isto é, a sucessão é controlada pela comunidade, embora o ambiente físico determine o padrão e o ritmo de alteração e imponha com frequência limites à possibilidade de desenvolvimento. (3) Culmina num ecossistema estabilizado [clímax]."

**Relevância Sylva:** confirma a sequência da Proposta §14 (perturbação → pioneiros → funções essenciais → comunidade madura) e o fato de a sucessão ser *dirigida e previsível* (justifica os estados `BARE → COLONIZING → PIONEER → DEVELOPING → MATURE`, implementados em `sylva_domain::SuccessionState`).

## 2. Quadro 9-1 — 24 atributos do desenvolvimento do ecossistema — p. 405–406 (PDF 411–412)

Modelo tabular de Odum (*Science*, 1969) comparando **fases jovens** e **fases maduras**:

| Atributo | Fase jovem | Fase madura |
|---|---|---|
| Razão P/R | Maior que 1 | Próxima de 1 |
| Produtividade (P/B) | Alta | Baixa |
| Biomassa | Baixa | Alta |
| Cadeias alimentares | Lineares, predominantemente de pastoreio | Tipo tecido, predominantemente de detritos |
| Espécies raras | Poucas | Muitas |
| Nutrientes | Ciclo **aberto**, vazamento | Ciclo **fechado**, conservação |
| Troca de nutrientes | Rápida | Lenta |
| Detritos na regeneração | Sem importância | Importante |
| Simbiose interna | Pouca organizada | Bem organizada |
| Especialização de nicho | Ampla | Estreita |
| Ciclos de vida | Curtos, simples | Longos, complexos |
| Seleção | Pressão para crescimento rápido (**selecção r**), *quantidade* | Pressão para controlo de retroação (**selecção K**), *qualidade* |
| Homeostasia geral | Não desenvolvida | Desenvolvida |
| Estabilidade (resistência) | Baixa | Alta |
| Informação | Baixa | Alta |

**Relevância Sylva:** é a lista de verificação natural para os experimentos de sucessão (E3) e para a métrica de maturidade `maturity_micro` / `M_r` da Proposta §14.

## 3. P/R como índice de maturidade — p. 406 (PDF 412)

> "P/R se aproxima de 1 à medida que a sucessão progride... A razão P/R poderá ser, deste modo, um excelente índice funcional da maturidade relativa do sistema."

Também (sucessão heterotrófica): em sistemas degradados/poluídos, R > P no início; a recuperação converge P/R → 1.

**Relevância Sylva:** proposta de métrica explícita — utilidade produzida por tick (P) sobre custo de manutenção (R) por região. Complementa o NUP da Proposta §16.1, que já calcula P − R, mas não a razão.

## 4. Factores limitantes — Cap. 5

- **"Lei" do mínimo de Liebig** — Cap. 5 §1, p. 167 (PDF 174): deficiência de qualquer fator limita o organismo.
- **"Lei" da tolerância de Shelford** — Cap. 5 §2, p. 169–170 (PDF 176–177): "Não apenas a exiguidade de qualquer coisa pode constituir um factor limitante... como propôs Liebig, mas também o seu excesso, como no caso de factores o calor, a luz e a água. Assim, os organismos têm um máximo e um mínimo ecológicos, que representam os limites de tolerância."
- **Conceito combinado** — Cap. 5 §3, p. 175 (PDF 182): "Qualquer condição que se aproxime ou exceda os limites de tolerância diz-se ser uma condição limitante."
- Fatores físicos detalhados: água, temperatura, gases, sais biogênicos, correntes/pressões, **solo** (§8) e **fogo** (§9) — Cap. 5, pp. 180–211 (PDF 187–218).

**Relevância Sylva:** `sylva_ecoid::tolerance::ToleranceProfile` implementa faixas `min/max` por dimensão (energia, compute, memória) — fiel a Shelford. Ver *lacunas* abaixo.

## 5. Habitat e nicho ecológico — Cap. 8 §1, p. 375 (PDF 381)

> "O habitat de um organismo é o local onde este vive... o nicho ecológico... inclui, não apenas o espaço físico ocupado por um organismo, mas também o seu papel funcional na comunidade (como, por exemplo, a sua posição trófica) e a sua posição nos gradientes ambientais de temperatura, humidade, pH, solo e outras condições de existência. Estes três aspectos... podem ser designados como nicho espacial ou de habitat, nicho trófico e nicho multidimensional ou de hipervolume. ... o habitat é a «morada» do organismo, e que o nicho é a sua «missão»."

**Relevância Sylva:** o perfil de tolerância + estratégia (`sylva-species`) = nicho multidimensional simplificado (gradientes de energia/compute/memória/solo) + nicho trófico (Producer/Consumer/Decomposer). Consistente.

Também do Cap. 8: **relógios biológicos** (§6), **padrões de conduta básica** (§7) e **conduta social** (§9) — análogos a `sylva-clock`, estações/dormência e seleção de ações (`selector.rs`).

## 6. Formas de crescimento J/S e capacidade de sustentação — Cap. 7 §8, p. 292 (PDF 299)

> "A população tem padrões característicos de aumento designados por formas de crescimento... a forma de crescimento em J e a forma de crescimento sigmoide ou em S." Na J, o crescimento é exponencial até "a resistência ambiental ou um outro limite se torna efectivo"; na S, a população tende a K (capacidade de sustentação).

**Relevância Sylva:** `sylva-soil` já expõe `compute/memory/energy/bandwidth_capacity` (equivalente a K por recurso), mas ainda não há regulação logística da densidade de ecóides por região.

## 7. Diversidade de espécies — Cap. 6 §4, p. 235 (PDF 242–244)

> "Uma percentagem relativamente pequena é como regra abundante... é o grande número de espécies raras que determina essencialmente a diversidade... A diversidade de espécies tende a ser pequena nos ecossistemas controlados fisicamente (sujeitos a fortes factores limitantes físico-químicos) e alta nos ecossistemas controlados biologicamente. ... Está directamente relacionada com a estabilidade, embora não se saiba até que ponto se trata de uma relação de causa-efeito."

Componentes: **riqueza** (S), **equidade/uniformidade** (*e*) e índice de **Shannon** (*H*) — Quadro 6-1. Sob tensão, a curva "achata": concentração de dominância em poucas espécies tolerantes.

**Relevância Sylva:** a Proposta §16.2 já usa exatamente Shannon (`D_H`), riqueza funcional (`D_F`) e equitabilidade (`J`). O aviso de causalidade incerta sustenta H1 como *hipótese testável* (como já está).

## 8. Ecotono e efeito de bordadura — Cap. 6 §6, p. 250 (PDF 257)

> "Um ecotono é a transição entre duas ou mais comunidades... Com frequência, tanto o número de espécies como a densidade da população de algumas espécies são maiores no ecotono do que nas comunidades que o marginam. A tendência para o aumento da variedade e da densidade nas uniões de comunidades é conhecida por efeito de bordadura."

**Relevância Sylva:** fronteiras entre regiões podem ser medidas: predição de que a diversidade funcional é *maior* nas fronteiras do que no interior das regiões.

## 9. Ecologia de sistemas e modelação — Cap. 10, pp. 445–448 (PDF 450–453)

- **Organização hierárquica / caixas negras:** não é preciso conhecer os subcomponentes para prever o comportamento de um nível — justifica a arquitetura em camadas do Sylva (ecóide → região → mundo).
- **Objetivos da modelação:** os modelos avaliam-se por três metas — **realismo, precisão e generalidade**; "o fracasso de um modelo para prever a alteração é em si mesmo útil, uma vez que pode evidenciar falhas no esquema conceptual básico".
- Linguagem de circuitos de energia (Cap. 3): entradas/subsídios (+) e tensões (−) quantificáveis, "escoador de calor" (entropia) — analogia direta com o vetor ambiental `A(t) = [w, s, c, p, e]` da Proposta §13.

---

## Consistências verificadas (Odum ↔ Sylva)

| Conceito de Odum | Estado no Sylva |
|---|---|
| Sucessão dirigida e previsível, culmina em estado estabilizado | `SuccessionState` (8 estados) + `maturity_micro` + H4/E3 ✔ |
| Espécies pioneiras / selecção r → selecção K | `SpeciesType::Pioneer`, `PioneerStrategy` vs `DefenderStrategy` ✔ |
| Tolerância de Shelford (mínimo e máximo) | `ToleranceProfile::is_within_tolerance` (min/max) ✔ |
| Nicho = habitat + papel trófico + gradientes | Perfil de tolerância + `sylva-species` strategies ✔ |
| Níveis tróficos: produtores/consumidores/decompositores | `Producer/Consumer/Decomposer` (+ Mutualist, Defender, Pioneer) ✔ |
| Shannon, riqueza, equidade | Proposta §16.2 (`D_H`, `D_F`, `J`) ✔ |
| Capacidade de sustentação (K) por recurso | `*_capacity` em `sylva-soil` ✔ |
| Ciclos fechados de nutrientes / papel dos detritos | H2, H7, decompositores, "madeira morta" ✔ |
| Homeostasia / homeostase geral | Limiares `stress_threshold`, `dormant_threshold` ✔ |
| Relógios biológicos e dormência | `sylva-clock`, estações (§13), `dormant_threshold` ✔ |
| Análise de sistemas, previsibilidade testável | Experimentos E0–E10, H1–H7 ✔ |

## Lacunas e adições sugeridas (não contradizem; acrescentam)

1. **Razão P/R por região** como índice de maturidade (odum p. 406) — barato de calcular, acrescentar à métrica `M_r`.
2. **Quadro 9-1 como checklist dos experimentos** — mapear os 24 atributos a métricas Sylva; usá-los no E3 (sucessão) e na comparação de fases jovem/madura.
3. **Efeito de bordadura (H8)** — testar se diversidade é maior nas fronteiras entre regiões; o termo "ecotono" não aparece na Proposta.
4. **Índice de dominância** — sob tensão, Odum prevê concentração em poucas espécies tolerantes; complementa H1 com uma predição direcional mensurável.
5. **Onde ótimo na tolerância** — Shelford tem *faixa com zona ótima*, não apenas min/max; e `stress_level` atual pune excesso só em energia (não em compute/memória) — assimetria a corrigir. **Implementado em P0.Od.5** (`tolerance.rs`): `ToleranceBand` com `opt_min/opt_max`, `is_optimal`, `stress` simétrico em todas as dimensões e `optimal_ratio`; 18 testes passando.
6. **Regulação logística densidade-dependente** — aproximar a ocupação de ecóides de uma curva sigmoid até K; o custo de sobreposição das copas (H3) é um análogo espacial, mas falta a regulação populacional.
7. **Razão de fechamento de ciclos** — fração do trabalho que passa pelo caminho de detritos/reciclagem (mede H7 com a linguagem do Odum: ciclo aberto → fechado).
8. **Critérios de avaliação de modelo** — realismo/precisão/generalidade (Cap. 10) como rubrica para os relatórios de experimento.
