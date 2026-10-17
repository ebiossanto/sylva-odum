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
