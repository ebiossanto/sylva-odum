# Backlog de Implementação — Sylva P0

> Ordenado por prioridade. Cada item deve ter: descrição, critérios de aceitação, dependências.

---

## Fase 0: Fundação e Contratos

- [x] **P0.0.1** — Criar workspace Rust (`cargo workspace`) com estrutura de crates
- [x] **P0.0.2** — Implementar IDs tipados (`WorldId`, `RegionId`, `EcoidId`, `Tick`, etc.)
- [x] **P0.0.3** — Implementar relógio lógico de ticks
- [x] **P0.0.4** — Definir unidades de recursos (`ResourceUnits`, `MicroRatio`)
- [x] **P0.0.5** — Implementar enumerações de domínio (`SpeciesType`, `LifecycleState`, `SuccessionState`)
- [x] **P0.0.6** — Implementar serialização determinística (JSON canônico)
- [x] **P0.0.7** — Definir erros de domínio
- [x] **P0.0.8** — Implementar configuração versionada
- [x] **P0.0.9** — Implementar gerador pseudoaleatório controlado (seed)
- [x] **P0.0.10** — Implementar hashing canônico
- [x] **P0.0.11** — Definir eventos básicos (tipos e estrutura)

**Critério de saída**: Objetos serializados deterministicamente; mesma semente produz mesma sequência; IDs de categorias diferentes não podem ser confundidos; valores de recursos não podem ser negativos.

---

## Fase 1: Mundo, Regiões, Solos e Topologia

- [x] **P0.1.1** — Implementar carregamento de mundo JSON
- [x] **P0.1.2** — Implementar localidades (`Location`)
- [x] **P0.1.3** — Implementar regiões (`Region`)
- [x] **P0.1.4** — Implementar tipos de solo (`SoilProfile`)
- [x] **P0.1.5** — Implementar enlaces (`Link`) com capacidade e confiabilidade
- [x] **P0.1.6** — Implementar distância ecológica
- [x] **P0.1.7** — Implementar inventários de recursos
- [x] **P0.1.8** — Implementar calendário de ticks
- [x] **P0.1.9** — Criar configuração `config/worlds/minimal.json` (4 regiões, 12 localidades, 3 solos, 16 enlaces, 5 recursos)
- [x] **P0.1.10** — Implementar snapshot e restauração

**Critério de saída**: Simulador carrega mundo JSON, valida topologia, avança ticks, atualiza recursos, produz/restaura snapshot com mesmo digest.

---

## Fase 2: Ecóides e Espécies

- [x] **P0.2.1** — Implementar estrutura do ecóide (`EcoidState`)
- [x] **P0.2.2** — Implementar ciclo de vida (SEED → GERMINATING → ACTIVE → ... → DEAD)
- [x] **P0.2.3** — Implementar linhagens (`Lineage`)
- [x] **P0.2.4** — Implementar capacidades (`Capability`)
- [x] **P0.2.5** — Implementar tolerâncias
- [x] **P0.2.6** — Implementar 6 espécies como políticas determinísticas
- [x] **P0.2.7** — Implementar percepção local (`PerceptionSystem`)
- [x] **P0.2.8** — Implementar seleção de ação (`ActionSelector`)
- [x] **P0.2.9** — Implementar orçamentos individuais

**Critério de saída**: Cada espécie reage diferente ao mesmo ambiente; ecóides não enxergam estado global; só propõem ações permitidas; morte/dormência/germinação registradas.

---

## Fase 3: Tarefas e Cadeias Funcionais

- [x] **P0.3.1** — Implementar geração de tarefas
- [x] **P0.3.2** — Implementar anúncio e aceitação
- [x] **P0.3.3** — Implementar delegação e execução
- [x] **P0.3.4** — Implementar validação e conclusão
- [x] **P0.3.5** — Implementar expiração
- [x] **P0.3.6** — Implementar cadeia de contribuições
- [x] **P0.3.7** — Implementar frutos

**Critério de saída**: Tarefa CLASSIFY segue cadeia produtor → mutualista → consumidor → defensor → memória; contribuições conservam autoria, linhagem e custo.

---

## Fase 4: Fronteira Constitucional e Gateway

- [ ] **P0.4.1** — Implementar propostas de ação
- [ ] **P0.4.2** — Implementar obrigações
- [ ] **P0.4.3** — Implementar verificador de invariantes
- [ ] **P0.4.4** — Implementar política versionada
- [ ] **P0.4.5** — Implementar decisão (authorize/reject)
- [ ] **P0.4.6** — Implementar reserva atômica de recursos
- [ ] **P0.4.7** — Implementar gateway de efeitos
- [ ] **P0.4.8** — Implementar recibos de efeito
- [ ] **P0.4.9** — Implementar recuperação conservadora

**Critério de saída**: Nenhum teste altera o mundo sem passar por `EffectGateway`.

---

## Fase 5: Folhas e Perturbação de Vento

- [ ] **P0.5.1** — Implementar folhas (`LeafState`)
- [ ] **P0.5.2** — Implementar cálculo de pressão de abscisão
- [ ] **P0.5.3** — Implementar descarte seguro (respeitar redundância mínima)
- [ ] **P0.5.4** — Implementar regeneração de folhas
- [ ] **P0.5.5** — Liberar experimento E1

**Critério de saída**: Descarte preferencial de folhas pouco úteis; preservação de redundância mínima; saturação natural; regeneração após redução do vento.

---

## Fase 6: Resíduos e Decompositores

- [ ] **P0.6.1** — Implementar classificação de resíduos
- [ ] **P0.6.2** — Implementar inventário e retenção
- [ ] **P0.6.3** — Implementar deduplicação e compressão
- [ ] **P0.6.4** — Implementar arquivamento e extração de conhecimento
- [ ] **P0.6.5** — Implementar destruição segura
- [ ] **P0.6.6** — Implementar húmus digital
- [ ] **P0.6.7** — Liberar experimento E6

**Critério de saída**: Nenhuma última cópia crítica destruída; rastreabilidade entre original e material recuperado; armazenamento cresce menos que sem decompositor.

---

## Fase 7: Micélio e Anti-entropia

- [ ] **P0.7.1** — Implementar nó micelial
- [ ] **P0.7.2** — Implementar resumo de recursos e digest
- [ ] **P0.7.3** — Implementar comparação e paginação
- [ ] **P0.7.4** — Implementar transferência diferencial
- [ ] **P0.7.5** — Implementar sementes miceliais
- [ ] **P0.7.6** — Implementar detecção de conflito
- [ ] **P0.7.7** — Implementar reconciliação após partição
- [ ] **P0.7.8** — Liberar experimento E5

**Critério de saída**: Micélio converge para mesmo inventário funcional que sincronização completa, usando menos transferência.

---

## Fase 8: Sucessão Regional

- [ ] **P0.8.1** — Implementar avaliação de saúde regional
- [ ] **P0.8.2** — Implementar estados de sucessão
- [ ] **P0.8.3** — Implementar colonização e pioneiros
- [ ] **P0.8.4** — Implementar recrutamento
- [ ] **P0.8.5** — Implementar restauração de função mínima
- [ ] **P0.8.6** — Liberar experimento E3

**Critério de saída**: Sucessão restaura pelo menos uma função essencial antes da reconstrução monolítica.

---

## Fase 9: Estações e Mudança Climática

- [ ] **P0.9.1** — Implementar estado climático
- [ ] **P0.9.2** — Implementar estação operacional
- [ ] **P0.9.3** — Implementar transições graduais
- [ ] **P0.9.4** — Implementar memória climática
- [ ] **P0.9.5** — Diferenciar perturbação de clima
- [ ] **P0.9.6** — Liberar experimentos E4 e E9

**Critério de saída**: Oscilações curtas não causam reconfiguração estrutural completa.

---

## Fase 10: Defesa e Integração NCAP

- [ ] **P0.10.1** — Implementar identidade Ed25519
- [ ] **P0.10.2** — Implementar envelope NCAP
- [ ] **P0.10.3** — Implementar políticas de membros
- [ ] **P0.10.4** — Implementar quarentena e revogação
- [ ] **P0.10.5** — Implementar limitação de taxa
- [ ] **P0.10.6** — Implementar evidências
- [ ] **P0.10.7** — Simular mensagens adversariais
- [ ] **P0.10.8** — Liberar experimento E7

**Critério de saída**: Ações inválidas consomem orçamento limitado, mas não produzem efeitos no mundo.

---

## Fase 11: Métricas e Campanha Experimental

- [ ] **P0.11.1** — Implementar agregações incrementais
- [ ] **P0.11.2** — Implementar séries temporais
- [ ] **P0.11.3** — Implementar replicações pareadas
- [ ] **P0.11.4** — Implementar checkpoints
- [ ] **P0.11.5** — Implementar exportação CSV e JSON
- [ ] **P0.11.6** — Implementar comparação entre tratamentos
- [ ] **P0.11.7** — Implementar relatório de invariantes
- [ ] **P0.11.8** — Executar campanha completa E0–E10

**Critério de saída**: Cada resultado reproduzível por `experiment_id + run_id + seed + configuration_digest + policy_digest + simulator_version`.

---

## Itens de Literatura — Odum, *Fundamentos de Ecologia* (6.ª ed.)

> Derivados da revisão do livro de referência (ver `docs/referencias/Odum_Fundamentos_Excertos.md`).
> Não contradizem a proposta; estendem métricas e experimentos com conceitos consagrados de ecologia de ecossistemas.
> Cada item tem descrição, critério de aceitação e dependências, conforme o cabeçalho deste backlog.

- [ ] **P0.Od.1** — Implementar razão P/R por região como índice de maturidade
  - *Conceito*: Odum (p. 406): "P/R se aproxima de 1 à medida que a sucessão progride... um excelente índice funcional da maturidade relativa do sistema".
  - *O quê*: razão entre utilidade produzida (P) e custo de manutenção (R) por região por tick; em regiões degradadas começa abaixo de 1 (sucessão heterotrófica) e converge para 1 na recuperação.
  - *Critério de aceitação*: métrica exportada por região e tick; correlaciona-se com `succession_state`; E3 reporta P/R por estágio de sucessão.
  - *Dependências*: Fase 8 (estados de sucessão), Fase 11 (agregações). Alimenta a métrica de maturidade `M_r` (Proposta §14).

- [ ] **P0.Od.2** — Mapear o Quadro 9-1 (24 atributos do desenvolvimento) a métricas Sylva
  - *Conceito*: modelo tabular de Odum (pp. 405–406) comparando fases jovens e maduras do ecossistema.
  - *O quê*: tabela de rastreabilidade atributo → métrica Sylva (existente ou a criar); identifica lacunas mensuráveis de uma vez.
  - *Critério de aceitação*: documento de rastreabilidade cobrindo os 24 atributos; E3 e o relatório de métricas citam a tabela.
  - *Dependências*: Fase 11.

- [ ] **P0.Od.3** — Testar efeito de bordadura (nova hipótese H8)
  - *Conceito*: Odum (p. 250): no ecotono — transição entre comunidades — número de espécies e densidade tendem a ser maiores que nas comunidades vizinhas ("efeito de bordadura").
  - *O quê*: métrica de diversidade nas fronteiras entre regiões vs. interior; hipótese H8: "fronteiras funcionais entre regiões suportam diversidade funcional maior que o interior, ao mesmo custo total".
  - *Critério de aceitação*: comparação pareada borda/interior no experimento (extensão de E3 ou experimento novo); H8 registrada na Proposta §18 ao lado de H1–H7.
  - *Dependências*: Fase 8, Fase 11.

- [ ] **P0.Od.4** — Implementar índice de dominância e predição sob tensão
  - *Conceito*: Odum (p. 235): sob tensão a curva de diversidade se achatava — concentração de dominância em poucas espécies tolerantes; diversidade alta em sistemas controlados biologicamente, baixa em controlados fisicamente.
  - *O quê*: índice de dominância (fração da capacidade total detida pelo tipo funcional mais abundante) + predição direcional verificável: sob perturbação forte, dominância sobe e riqueza funcional cai.
  - *Critério de aceitação*: métrica por região e tick; H1 passa a ter resultado quantitativo (dominância × recuperação), não apenas comparação binária.
  - *Dependências*: Fase 11. Complementa H1.

- [x] **P0.Od.5** — Adicionar zona ótima às tolerâncias e corrigir assimetria do stress
  - *Conceito*: Shelford (pp. 169–170): cada fator tem mínimo, máximo e faixa ótima de tolerância.
  - *O quê*: faixa ótima por dimensão em `ToleranceProfile` (energia, compute, memória) com curva de aptidão gradual; corrigir `stress_level` para punir excesso também em compute e memória (hoje só em energia).
  - *Critério de aceitação*: `stress_level` trata min/max simetricamente em todas as dimensões; teste de unidade cobrindo excesso de compute/memória; indivíduos na zona ótima têm aptidão máxima.
  - *Dependências*: nenhuma — melhoria direta em `sylva-ecoid/tolerance.rs` (Fase 2, já concluída). **Implementado** (`ToleranceBand` com `is_optimal`/`stress` simétrico; `optimal_ratio`; 14 testes novos; `cargo test -p sylva-ecoid` → 18/18 ok).

- [ ] **P0.Od.6** — Implementar regulação logística densidade-dependente
  - *Conceito*: Odum (p. 292): crescimento em J até a resistência ambiental tornar-se efetiva; forma sigmoide converge para a capacidade de sustentação K.
  - *O quê*: limite logístico de ecóides por região usando as `*_capacity` do solo como K; custo de competição crescente com a densidade (complementa o custo de sobreposição das copas, H3).
  - *Critério de aceitação*: população de ecóides por região segue curva sigmoide sob recursos constantes; teste com crescimento exponencial inicial amortecido até K.
  - *Dependências*: Fase 8 (colonização e recrutamento).

- [ ] **P0.Od.7** — Implementar razão de fechamento de ciclos
  - *Conceito*: Odum (Quadro 9-1): ciclos de nutrientes abertos (fase jovem) → fechados (fase madura); papel dos detritos na regeneração cresce com a maturidade.
  - *O quê*: fração do trabalho/conhecimento que passa pelo caminho de detritos (decompositores da Fase 6) em vez de recursos virgens; reportada por região e estágio.
  - *Critério de aceitação*: métrica exportável; regiões maduras mostram fração maior que regiões jovens no E3; mede H7 com a linguagem do próprio Odum.
  - *Dependências*: Fase 6, Fase 11.

- [ ] **P0.Od.8** — Adotar critérios de avaliação de modelo (realismo, precisão, generalidade)
  - *Conceito*: Odum (Cap. 10, pp. 447–448): modelos avaliam-se por três metas — realismo, precisão e generalidade; "o fracasso de um modelo para prever a alteração é em si mesmo útil".
  - *O quê*: rubrica de três critérios nos relatórios de experimento (Fase 11); cada experimento declara explicitamente os trade-offs assumidos.
  - *Critério de aceitação*: template de relatório com os três campos; a campanha E0–E10 produz avaliação por experimento.
  - *Dependências*: Fase 11.
