# SYLVA P0 — Documento de Handoff para Desenvolvimento

> **Propósito**: Permitir que qualquer IA ou colaborador humano compreenda a origem, os conceitos, as decisões, o estado técnico, as interfaces, as hipóteses e os próximos passos do trabalho sem depender do histórico completo da conversa.

| Campo | Valor |
|-------|-------|
| Identificador | SYLVA-P0-HANDOFF-001 |
| Versão | 0.1 |
| Classificação | Documento vivo de arquitetura, pesquisa e continuidade |
| Dono conceitual | Euzebio Soares Dos Santos |
| Escopo | Sylva P0: arquitetura, dados, APIs, experimentos e colaboração |
| Estado | BASELINE_SPEC |
| Próxima revisão | Após criação do workspace e conclusão do marco P0.1 |

---

## Como usar este documento

1. Uma IA nova deve ler primeiro as seções 1 a 5 para compreender a intenção e os limites.
2. Antes de escrever código, deve consultar as seções 8 a 13 para contratos, dados, APIs e invariantes.
3. Antes de alterar arquitetura, deve registrar uma decisão no formato ADR descrito na seção 18.
4. Antes de declarar um experimento bem-sucedido, deve aplicar as regras de reprodutibilidade e análise da seção 15.
5. Após cada sessão, deve preencher o bloco de handoff da seção 19 e manter o backlog da seção 20.

### Legenda de maturidade

| Marca | Significado | Uso |
|-------|-------------|-----|
| CONCEITO | Ideia ainda não validada | Não tratar como mecanismo comprovado |
| ESPECIFICADO | Contrato ou comportamento definido | Pode orientar implementação |
| IMPLEMENTADO | Código existente | Ainda requer testes e revisão |
| VALIDADO | Passou pelos testes definidos | Pode compor baseline experimental |
| EVIDÊNCIA | Resultado empírico reproduzido | Pode apoiar afirmação científica |
| ABERTO | Questão sem resolução | Manter hipóteses concorrentes |

---

## 1. Resumo executivo

O Sylva P0 é a especificação de um simulador de ecossistema computacional distribuído. Ele investiga se mecanismos inspirados em ecologia de sistemas podem aumentar resiliência, adaptação, longevidade operacional e uso circular de recursos em sistemas compostos por agentes heterogêneos.

A unidade básica é o **ecóide**: um agente limitado, identificado, localizado e pertencente a uma espécie funcional. Ecóides formam populações e regiões; consomem recursos; mantêm folhas operacionais descartáveis; produzem frutos; geram resíduos; criam sementes; estabelecem relações; entram em dormência; migram; degradam-se; e podem ser decompostos. Um **micélio digital** realiza integração lenta, sincronização diferencial, circulação de sementes e reciclagem.

**Pergunta central**: Mecanismos ecológicos aumentam resiliência, longevidade e adaptação sem introduzir custo de coordenação, instabilidade ou complexidade excessivos?

**Entregável P0**: Simulador determinístico orientado a ticks e eventos, com quatro regiões funcionais, três tipos de solo, seis espécies iniciais, entre 30 e 100 ecóides, recursos contabilizados, fronteira constitucional com falha fechada, gateway exclusivo de efeitos, persistência SQLite, snapshots, ledger encadeado, experimentos E0 a E10 com controles, ablações e sementes reproduzíveis.

---

## 2. Origem, motivação e conexão com o trabalho anterior

A ideia nasceu da observação de uma floresta como sistema dinâmico complexo. O trabalho anterior já estabeleceu componentes que podem servir de base:

| Base anterior | Papel no Sylva |
|---------------|----------------|
| Células e regiões | Tornam-se ecóides, populações e regiões ecológico-computacionais |
| NCAP | Envelope autenticado para eventos e sincronização distribuída |
| Identidades Ed25519 | Permitem reconhecer partes, linhagens e autores de efeitos |
| Anti-entropia | Base para o micélio diferencial |
| Registro do organismo | Base para mapa versionado de regiões e recuperação |
| MutaCore | Fronteira constitucional que verifica propostas antes de efeitos |
| Consenso regional | Reservado para reconfigurações críticas, não para cada interação local |

---

## 3. Glossário canônico

| Termo | Definição operacional |
|-------|----------------------|
| Sylva | O organismo-ecossistema computacional completo |
| Ecóide | Agente autônomo limitado, identificado, localizado e pertencente a uma espécie funcional |
| Espécie | Estratégia funcional registrada que define capacidades, custos e respostas |
| Folha | Processo, hipótese, cache, tarefa ou relação temporária sujeita a descarte |
| Fruto | Resultado útil validado e acompanhado de proveniência |
| Semente | Pacote mínimo verificável capaz de reinstanciar uma capacidade |
| Solo | Perfil local de CPU, memória, energia, banda, confiabilidade e sensores |
| Copa | Campo adaptativo de comunicação, atenção ou influência |
| Micélio | Sobreposição lenta de integração, reciclagem e anti-entropia |
| Resíduo | Artefato sem uso ativo que aguarda avaliação de reutilização ou destruição |
| Húmus digital | Conhecimento ou componentes recuperados pelo decompositor |
| Estação | Modo operacional recorrente do ecossistema |
| Clima | Regime ambiental de longo prazo |
| Perturbação | Evento temporário como vento, seca, partição, falha ou praga |
| Sucessão | Recuperação regional por estágios funcionais |
| Fronteira | Mecanismo confiável que autoriza ou rejeita propostas de efeito |
| Gateway | Único componente autorizado a modificar o estado do mundo |

---

## 4. Objetivos, não objetivos e afirmações permitidas

### Objetivos científicos
- Medir a relação entre diversidade funcional, redundância heterogênea e recuperação
- Comparar descarte adaptativo com políticas simples de redução de carga
- Avaliar reciclagem de resíduos digitais e crescimento de armazenamento
- Testar sucessão regional contra reconstrução monolítica e restauração por snapshot
- Medir benefícios e custos do micélio diferencial
- Identificar regimes de instabilidade, oscilação e custo de coordenação

### Objetivos de engenharia
- Criar uma base determinística, auditável, modular e reproduzível
- Impedir alterações fora do gateway
- Permitir experimentos pareados e ablação de componentes
- Preservar resultados negativos e contraexemplos
- Preparar futura integração com dispositivos físicos sem incluí-los no P0

### Não objetivos do P0
- Criar vida artificial consciente ou uma AGI
- Provar que ecossistemas naturais e sistemas digitais são equivalentes
- Executar mutação arbitrária de código em produção
- Permitir reprodução autônoma fora do simulador
- Usar consenso bizantino em cada decisão local
- Controlar equipamentos físicos ou recursos financeiros
- Usar blockchain completa como requisito arquitetural

### Regra epistemológica
Uma metáfora sugere hipóteses; somente mecanismos definidos, controles adequados e resultados reproduzíveis sustentam conclusões.

---

## 5. Arquitetura de confiança

O Sylva é dividido em três planos:

```
┌─────────────────────────────────────────────────────────┐
│ PLANO ECOLÓGICO                                         │
│ Ecóides, espécies, folhas, recursos, relações e regiões │
└───────────────────────────┬─────────────────────────────┘
                            │ propostas
                            ▼
┌─────────────────────────────────────────────────────────┐
│ PLANO CONSTITUCIONAL                                    │
│ Invariantes, identidades, políticas e autorização       │
└───────────────────────────┬─────────────────────────────┘
                            │ ações autorizadas
                            ▼
┌─────────────────────────────────────────────────────────┐
│ PLANO FÍSICO SIMULADO                                   │
│ Recursos, topologia, clima, perturbações e efeitos      │
└─────────────────────────────────────────────────────────┘
```

### Princípios obrigatórios

1. **Determinismo reproduzível**: mesma configuração + política + versão + semente + intervenções = mesmo resultado lógico
2. **Escrita exclusivamente pelo gateway**: nenhum agente modifica diretamente o mundo
3. **Observador sem autoridade**: métricas não influenciam decisões
4. **Estado derivado de eventos e snapshots**: ledger é a origem histórica
5. **Extensibilidade sem mutação irrestrita**: novas espécies são módulos registrados

---

## 6. Estrutura do workspace

```
sylva-p0/
├── Cargo.toml
├── rust-toolchain.toml
├── README.md
├── config/
│   ├── worlds/
│   ├── policies/
│   ├── species/
│   └── experiments/
├── migrations/
├── schemas/
│   ├── json/
│   ├── ncap/
│   └── openapi/
├── crates/
│   ├── sylva-domain
│   ├── sylva-clock
│   ├── sylva-world
│   ├── sylva-soil
│   ├── sylva-resource
│   ├── sylva-ecoid
│   ├── sylva-species
│   ├── sylva-leaf
│   ├── sylva-task
│   ├── sylva-relation
│   ├── sylva-waste
│   ├── sylva-mycelium
│   ├── sylva-season
│   ├── sylva-disturbance
│   ├── sylva-succession
│   ├── sylva-policy
│   ├── sylva-invariant
│   ├── sylva-gateway
│   ├── sylva-ledger
│   ├── sylva-store-sqlite
│   ├── sylva-metrics
│   ├── sylva-experiment
│   ├── sylva-runtime
│   ├── sylva-ncap
│   ├── sylva-api
│   └── sylva-cli
├── tests/
│   ├── integration/
│   ├── invariants/
│   ├── experiments/
│   └── recovery/
└── docs/
    ├── architecture.md
    ├── data-model.md
    ├── api.md
    ├── experiments.md
    └── invariants.md
```

---

## 7. Ordem recomendada de implementação

### Marco P0.1: mundo determinístico
- grafo ambiental; regiões; solos; recursos; ticks; ledger; sementes reproduzíveis

### Marco P0.2: ecóides e tarefas
- ciclo de vida; espécies; capacidades; tarefas; decisões locais

### Marco P0.3: metabolismo
- energia; CPU; memória; largura de banda; reservas; dormência

### Marco P0.4: folhas e vento
- folhas; pressão de descarte; invariantes de criticidade; experimento E1

### Marco P0.5: decomposição
- resíduos; decompositores; reciclagem; experimento E6

### Marco P0.6: micélio
- resumos; anti-entropia; sementes; experimento E5

### Marco P0.7: sucessão
- estados regionais; pioneiros; recolonização; experimento E3

### Marco P0.8: defesa
- identidades; políticas; quarentena; agentes adversariais; experimento E7

### Marco P0.9: campanha experimental
- E0 a E10; repetições; análise; relatório científico

---

## 8. Convenções do banco

### Identificadores
Todos os IDs são strings imutáveis com prefixos: `world_`, `region_`, `location_`, `ecoid_`, `lineage_`, `leaf_`, `task_`, `fruit_`, `waste_`, `proposal_`, `effect_`, `event_`, `experiment_`, `run_`, `snapshot_`.

### Timestamps
O simulador usa `tick BIGINT`. Datas reais servem apenas para auditoria externa.

### Valores numéricos
Recursos usarão inteiros escalados: 1 unidade lógica = 1.000 microunidades. Evita-se usar `REAL` na lógica de conservação.

---

## 9. API HTTP

Prefixo: `/api/v1`

A API será administrativa e experimental. Ecóides internos não dependem de HTTP para agir.

### Endpoints principais
- `POST /api/v1/worlds` — criar mundo
- `GET /api/v1/worlds/{world_id}` — consultar mundo
- `POST /api/v1/worlds/{world_id}/start` — iniciar
- `POST /api/v1/worlds/{world_id}/pause` — pausar
- `POST /api/v1/worlds/{world_id}/ticks` — avançar manualmente
- `GET /api/v1/worlds/{world_id}/snapshot` — obter snapshot
- `GET /api/v1/worlds/{world_id}/regions` — listar regiões
- `GET /api/v1/worlds/{world_id}/ecoids` — listar ecóides
- `POST /api/v1/worlds/{world_id}/tasks` — criar tarefa
- `POST /api/v1/worlds/{world_id}/disturbances` — aplicar perturbação
- `GET /api/v1/worlds/{world_id}/metrics` — consultar métricas
- `POST /api/v1/experiments` — criar experimento
- `POST /api/v1/experiments/{experiment_id}/run` — executar experimento

---

## 10. Erros da API

Formato uniforme:
```json
{
  "error": {
    "code": "INVARIANT_VIOLATION",
    "message": "A ação removeria o último executor da função PLAN.",
    "correlation_id": "corr_01J...",
    "details": { ... }
  }
}
```

Códigos principais: `WORLD_NOT_FOUND`, `VERSION_CONFLICT`, `INVALID_CONFIGURATION`, `INVALID_STATE_TRANSITION`, `RESOURCE_EXHAUSTED`, `RESOURCE_CONSERVATION_FAILED`, `INVARIANT_VIOLATION`, `INVARIANT_UNKNOWN`, `AUTHORIZATION_EXPIRED`, `AUTHORIZATION_REPLAY`, `POLICY_VERSION_MISMATCH`, `IDENTITY_REVOKED`, `LAST_CRITICAL_COPY`, `REGION_UNAVAILABLE`, `TASK_DEADLINE_EXCEEDED`, `SYNC_SNAPSHOT_MISMATCH`, `CURSOR_INVALID`, `CURSOR_EXPIRED`.

---

## 11. Testes obrigatórios

### Testes unitários
- transições de ciclo de vida; pressão de descarte; balanço de recursos; cálculo de diversidade; seleção de espécies; transições de sucessão; paginação micelial; serialização canônica

### Testes de propriedades
- recursos nunca negativos; conservação contábil; `MicroRatio` sempre dentro da faixa; nenhuma autorização usada duas vezes; nenhuma última cópia crítica destruída; nenhum ecóide morto executa ação; a mesma semente produz o mesmo digest

### Testes de integração
- tarefa completa entre regiões; vento seguido de recuperação; decomposição e reutilização; partição e anti-entropia; perda e sucessão regional; quarentena de agente adversarial; restauração por snapshot

### Testes adversariais
- evento duplicado; assinatura inválida; cursor alterado; snapshot incompatível; versão de política antiga; estouro de reprodução; consumo superior à reserva; tarefa expirada; link particionado; efeito aplicado fora do tick autorizado

---

## 12. Definition of Done do Sylva P0

O P0 estará tecnicamente pronto quando:
- os onze experimentos puderem ser descritos por configuração
- pelo menos E0, E1, E3, E5, E6 e E7 estiverem automatizados
- cinquenta réplicas por tratamento puderem ser executadas
- o mesmo experimento for reproduzível por semente
- cada execução gerar eventos, métricas e digest final
- nenhuma alteração contornar o gateway
- snapshots forem restaurados sem divergência
- invariantes críticos tiverem testes de propriedade
- resíduos forem recuperados sem destruição incorreta
- a sucessão restaurar uma função essencial
- anti-entropia convergir após partição
- relatórios puderem ser exportados em JSON e CSV

---

## 13. Primeira entrega recomendada

A primeira versão executável deve ser o **Sylva P0.1**, contendo apenas:
- mundo determinístico; 4 regiões; 12 localidades; 3 solos; 6 espécies; 50 ecóides; tarefas simples; recursos contabilizados; folhas; vento; fronteira de invariantes; gateway; ledger SQLite; métricas básicas; experimento E0; experimento E1; CLI; API HTTP mínima

Comandos esperados:
```bash
cargo run -p sylva-cli -- world validate config/worlds/minimal.json
cargo run -p sylva-cli -- experiment run config/experiments/e0-baseline.json
cargo run -p sylva-cli -- experiment run config/experiments/e1-wind.json
cargo run -p sylva-cli -- report --experiment experiment_e1 --format json
```

---

## 14. ADR (Architecture Decision Records)

Toda decisão arquitetural deve ser registrada em `docs/adr/` no formato:

```markdown
# ADR-NNN: Título da Decisão

## Status
Proposta | Aceita | Rejeitada | Substituída

## Contexto
Por que esta decisão é necessária?

## Decisão
O que foi decidido?

## Consequências
Quais são os impactos positivos e negativos?
```

---

## 15. Bloco de Handoff

Após cada sessão de trabalho, preencher:

| Campo | Valor |
|-------|-------|
| Data | |
| Sessão | |
| O que foi feito | |
| O que ficou pendente | |
| Próximos passos | |
| Riscos identificados | |
| Decisões tomadas | |

---

## 16. Backlog

Ver arquivo `backlog/P0-implementation-backlog.md` para a lista completa de tarefas ordenadas por fase.
