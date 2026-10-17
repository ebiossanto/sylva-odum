# SYLVA ODUM — Workspace de Pesquisa e Desenvolvimento

> **Sylva P0**: Simulador de ecossistema computacional regenerativo distribuído, inspirado em princípios de ecologia de sistemas (Eugene P. Odum).

---

## Status do Projeto

| Item | Status |
|------|--------|
| Especificação arquitetural | **CONCLUÍDA** (ver `docs/`) |
| Implementação | **NÃO INICIADA** |
| Experimentos | **PLANEJADOS** (E0–E10) |
| Stack planejada | Rust + SQLite + HTTP/JSON |

---

## Estrutura do Workspace

```
SYLVA ODUM/
├── docs/                        # Documentação consolidada
│   ├── adr/                     # Architecture Decision Records
│   └── (documentos de referência)
├── research/                    # Pesquisa científica
│   ├── questions/               # Questões de pesquisa em aberto
│   └── papers/                  # Referências bibliográficas
├── src/sylva-p0/                # Código-fonte (workspace Rust)
│   ├── crates/                  # Módulos do simulador
│   ├── config/                  # Configurações (mundos, políticas, experimentos)
│   ├── migrations/              # Migrações SQLite
│   └── schemas/                 # JSON Schema, NCAP, OpenAPI
├── tests/                       # Testes automatizados
├── experiments/                 # Scripts e resultados experimentais
├── backlog/                     # Backlog de tarefas
└── README.md                    # Este arquivo
```

---

## Documentos de Referência

| Documento | Descrição |
|-----------|-----------|
| `docs/Proposta_Sylva.md` | Proposta completa: arquitetura, métricas, experimentos E0–E10 |
| `docs/Handoff_Desenvolvimento.md` | Documento de continuidade para IAs e colaboradores |

---

## Pergunta Central de Pesquisa

> **Mecanismos ecológicos aumentam resiliência, longevidade e adaptação sem introduzir custo de coordenação, instabilidade ou complexidade excessivos?**

---

## Hipóteses a Testar

| ID | Hipótese |
|----|----------|
| H1 | Diversidade funcional + redundância heterogênea → melhor recuperação de falhas correlacionadas |
| H2 | Decompositores reduzem crescimento de armazenamento e melhoram reutilização |
| H3 | Copas adaptativas reduzem congestionamento e preservam especialização |
| H4 | Sucessão restaura funções essenciais mais rápido que reconstrução monolítica |
| H5 | Micélio lento (escala temporal separada) reduz oscilações |
| H6 | Shedding ecológico preserva funções críticas melhor que redução uniforme |
| H7 | Ciclos fechados mantêm desempenho por mais tempo com recursos limitados |

---

## Próximos Passos

1. **Fase 0**: Implementar contratos fundamentais (IDs, relógio, recursos, eventos, erros)
2. **Fase 1**: Mundo, regiões, solos e topologia
3. **Fase 2**: Ecóides e espécies
4. **Fase 3**: Tarefas e cadeias funcionais
5. **Fase 4**: Fronteira constitutional e gateway
6. **Fases 5–11**: Ver seção de implementação do documento de handoff

---

## Convenções

- **Determinismo**: toda execução deve ser reproduzível por semente
- **Gateway exclusivo**: nenhuma alteração de estado fora do gateway
- **Observador sem autoridade**: métricas não influenciam decisões
- **Linguagem**: Rust (implementação), Markdown (documentação), JSON (configuração)
