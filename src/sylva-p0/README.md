# Sylva P0 — Workspace Rust

Simulador determinístico de ecossistema computacional regenerativo.

## Build

```bash
cargo build --workspace
```

## Test

```bash
cargo test --workspace
```

## Run

```bash
cargo run -p sylva-cli -- world validate config/worlds/minimal.json
```

## Crates

| Crate | Responsabilidade |
|-------|-----------------|
| `sylva-domain` | Tipos fundamentais e contratos |
| `sylva-clock` | Relógio lógico de ticks |
| `sylva-world` | Estado do mundo e topologia |
| `sylva-soil` | Perfis de solo |
| `sylva-resource` | Contabilidade de recursos |
| `sylva-ecoid` | Estado e ciclo de vida dos ecóides |
| `sylva-species` | Estratégias funcionais |
| `sylva-leaf` | Folhas e descarte adaptativo |
| `sylva-task` | Tarefas e cadeias funcionais |
| `sylva-relation` | Relações entre ecóides |
| `sylva-waste` | Resíduos e decomposição |
| `sylva-mycelium` | Micélio e anti-entropia |
| `sylva-season` | Estações e clima |
| `sylva-disturbance` | Perturbações |
| `sylva-succession` | Sucessão regional |
| `sylva-policy` | Políticas versionadas |
| `sylva-invariant` | Fronteira de invariantes |
| `sylva-gateway` | Gateway de efeitos |
| `sylva-ledger` | Ledger de eventos |
| `sylva-store-sqlite` | Persistência SQLite |
| `sylva-metrics` | Métricas |
| `sylva-experiment` | Motor de experimentos |
| `sylva-runtime` | Runtime determinístico |
| `sylva-ncap` | Integração NCAP |
| `sylva-api` | API HTTP |
| `sylva-cli` | Interface de linha de comando |
