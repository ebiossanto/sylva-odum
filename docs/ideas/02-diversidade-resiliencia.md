# Diversidade e Resiliência — Hipóteses Falsificáveis

> **Conexões:** H1 (diversidade → resiliência), Q1, E2, C4 (NVP/métrica de independência).
> **Disputa:** A1 (diversidade × estabilidade — refuta/qualifica fortemente).
> **Literatura:** May 1972; Ives & Carpenter 2007; Knight & Leveson 1986; Odum 1969.

---

## H1 restrita — Diversidade funcional reduz propagação de falhas correlacionadas quando a independência é verificada

### Formulação falsiável

> Sob falha correlacionada (mesmo shock afeta múltiplas espécies), sistemas com diversidade funcional D ≥ 4 espécies **e** matriz de correlação de falhas com coeficiente médio ρ < 0.3 recuperam-se **mais rápido** (T_recuperação) que monocultures (D = 1) com o mesmo custo total.

### Previsões quantitativas

- **T_recuperação(diversidade, ρ < 0.3)** < **T_recuperação(monoculture)** em ≥ 30%.
- **Taxa de falha simultânea** (fração de espécies que falham no mesmo tick sob o mesmo shock) < 0.4 quando ρ < 0.3; > 0.7 quando ρ > 0.7.
- **Para ρ > 0.7** (falhas altamente correlacionadas), a diversidade **não** reduz T_recuperação — ou pode até piorar ( Knight & Leveson 1986: erros de modelagem compartilhados).
- A curva de T_recuperação × diversidade é **não-monótica** quando ρ varia: para ρ < 0.3, mais diversidade = mais resiliência; para ρ > 0.7, mais diversidade ≈ mesma resiliência.

### Experimento

**Desenho:** E2 estendido. Dois eixos:
1. **Diversidade:** D ∈ {1, 2, 4, 6} espécies funcionais presentes.
2. **Independência:** ρ ∈ {0.1, 0.3, 0.7, 0.9} (controlada via sobreposição de tolerâncias e caminhos de execução).

**Tratamento de independência (crítico):**
- **ρ baixo (0.1–0.3):** espécies têm tolerâncias ativamente distintas (ex.: Pioneer tolera baixa energia, Consumer tolera alta energia) → falhas não correlacionadas.
- **ρ alto (0.7–0.9):** todas as espécies compartilham as mesmas tolerâncias (ex.: todas toleram a mesma faixa de energia) → falhas correlacionadas.

**Métricas:**
- `T_recuperação` — ticks até 90% da capacidade pré-perturbação.
- `matriz_correlacao_falhas` — correlação de Pearson entre vetores de falha das espécies sob o mesmo shock.
- `taxa_falha_simultanea` — fração de espécies que fazem transição para `DEGRADED` no mesmo tick.

**Código Rust (sketch):**

```rust
// sylva-resilience/src/experiment.rs

pub struct DiversityResilienceExperiment {
    pub world: World,
    pub diversity: usize,      // número de espécies presentes
    pub independence: f64,     // rho: 0.1 (independente) a 0.9 (correlacionado)
}

impl DiversityResilienceExperiment {
    pub fn run(&mut self, shock: ShockType) -> ResilienceReport {
        self.configure_species_tolerances(self.independence);
        let pre_capacity = self.world.total_capacity();
        
        // Aplicar shock correlacionado (afeta todas as espécies)
        self.apply_correlated_shock(shock);
        
        // Medir falhas por espécie
        let failures_by_species: HashMap<SpeciesType, Vec<bool>> = 
            self.world.species_failure_vectors();
        
        // Matriz de correlação
        let correlation_matrix = Self::compute_correlation(&failures_by_species);
        let avg_correlation = correlation_matrix.avg_off_diagonal();
        
        // Contar falhas simultâneas
        let simultaneous_failures = Self::count_simultaneous_failures(&failures_by_species);
        
        // Recuperação
        let mut t_recovery = None;
        for tick in 0..10_000 {
            self.world.tick();
            if self.world.total_capacity() >= 0.9 * pre_capacity {
                t_recovery = Some(tick);
                break;
            }
        }
        
        ResilienceReport {
            diversity: self.diversity,
            independence: self.independence,
            t_recovery,
            avg_correlation,
            simultaneous_failures,
        }
    }

    fn configure_species_tolerances(&mut self, rho: f64) {
        // rho baixo: tolerâncias distintas (ex.: Pioneer [20, 2000], Consumer [200, 10000])
        // rho alto: tolerâncias idênticas (ex.: todas [100, 5000])
        // Implementação: ajustar ToleranceProfile por espécie conforme rho
    }
}
```

**Python puro (sketch rápido para validar conceito):**

```python
import random
import math

def simulate_species_falhas(n_species, rho, n_ticks=1000, shock_tick=500):
    """Simula falhas correlacionadas entre espécies."""
    # Cada espécie tem uma probabilidade base de falha
    base_failure = [random.uniform(0.1, 0.5) for _ in range(n_species)]
    
    # Correlação: compartilham um fator comum
    failures = {s: [0] * n_ticks for s in range(n_species)}
    for t in range(n_ticks):
        if t == shock_tick:
            common_factor = random.random()  # fator comum de falha
            for s in range(n_species):
                # rho控制 correlação: rho=1 → todas falham juntas; rho=0 → independente
                p = rho * common_factor + (1 - rho) * base_failure[s]
                failures[s][t] = 1 if random.random() < p else 0
    return failures

def t_recovery(n_species, rho, threshold=0.9):
    """Ticks até recuperar 90% da capacidade."""
    capacity = [1.0] * n_species
    for t in range(1000):
        recovered = sum(1 for c in capacity if c >= threshold)
        if recovered / n_species >= threshold:
            return t
        for s in range(n_species):
            capacity[s] = min(1.0, capacity[s] + 0.05)
    return None

# Teste: diversidade ajuda quando rho é baixo?
for rho in [0.1, 0.3, 0.7, 0.9]:
    for d in [1, 2, 4, 6]:
        times = [t_recovery(d, rho) for _ in range(100)]
        avg_t = sum(t for t in times if t is not None) / len([t for t in times if t is not None])
        print(f"rho={rho}, D={d}: T_recuperação médio = {avg_t:.1f}")
```

**Critério de aceitação:** H1 restrita é **confirmada** se:
- T_recuperação(D=4, ρ<0.3) < 0.7 × T_recuperação(D=1) (diversidade ajuda quando independente).
- T_recuperação(D=4, ρ>0.7) ≥ T_recuperação(D=1) (diversidade não ajuda quando correlacionado).

**Critério de rejeição:** H1 restrita é **refutada** se:
- T_recuperação é o mesmo para todos os valores de ρ (a independência não importa).
- T_recuperação(D=4) ≥ T_recuperação(D=1) mesmo com ρ < 0.3 (diversidade não ajuda nem quando independente).

### Esforço estimado

**2–3 semanas.** A configuração de tolerâncias distintas por espécie é simples (ajustar `ToleranceProfile`), mas a medição da matriz de correlação de falhas e a análise estatística das réplicas (30+ por célula da matriz D × ρ) requerem cuidado.

### Riscos

- **Risco principal:** a independência pode ser difícil de garantir no modelo — todas as espécies compartilham o mesmo motor de execução, o mesmo allocator e o mesmo scheduler. Isso é análogo ao erro de modelagem comum de Knight & Leveson (A7 em `02-eixo-disputas.md`). A solução é usar tolerâncias ativamente distintas (P0.Od.5 ajuda aqui).
- **Risco secundário:** a hipótese pode ser não-testável se o modelo não tiver um mecanismo real de falha correlacionada. O shock precisa afetar as espécies de maneira diferente (senão, todas falham sempre juntas ou nunca).
- **Risco terciário:** a replicação estatística (30+ réplicas por célula) pode ser cara. Usar CRN (Common Random Numbers) para reduzir variância da diferença (Q11).

---

## H1b — Ótimo intermediário de diversidade: a relação não é monotônica

### Formulação falsiável

> Existe um ótimo intermediário de diversidade funcional D* que maximiza a resiliência (medida como 1/T_recuperação); para D > D*, a resiliência diminui porque o custo de coordenação supera o benefício da redundância.

### Previsões quantitativas

- **D*** está na faixa de **4–6 espécies** (chute baseado em Kauffman 1993 — modelo NK: custo de especialização cresce com diversidade).
- **Resiliência(D*)** > 1.3 × Resiliência(D=1) (monoculture).
- **Resiliência(D*)** > 1.2 × Resiliência(D=8) (sobrediversificação).
- A curva é **não-monótonica**: sobe de D=1 a D*, depois desce.

### Experimento

**Desenho:** E2 estendido com varredura de diversidade D ∈ {1, 2, 4, 6, 8, 12}.

**Métricas:**
- `Resiliência` = 1 / T_recuperação.
- `Custo_coordenação` = número de mensagens trocadas por tick entre ecóides de espécies distintas.
- `Redundância` = número médio de ecóides por função essencial.

**Código Rust (sketch):**

```rust
// sylva-resilience/src/diversity_sweep.rs

pub struct DiversitySweep {
    pub world: World,
    pub diversity_levels: Vec<usize>, // [1, 2, 4, 6, 8, 12]
}

impl DiversitySweep {
    pub fn run(&mut self) -> Vec<DiversityPoint> {
        let mut results = Vec::new();
        for &d in &self.diversity_levels {
            for rep in 0..30 { // 30 réplicas
                let mut world = self.world.clone_with_seed(1000 + rep as u64);
                world.restrict_to_diversity(d);
                
                let t_recovery = self.measure_recovery(&mut world);
                let coordination_cost = self.measure_coordination_cost(&world);
                let redundancy = self.measure_redundancy(&world);
                
                results.push(DiversityPoint {
                    diversity: d,
                    seed: 1000 + rep as u64,
                    t_recovery,
                    coordination_cost,
                    redundancy,
                });
            }
        }
        results
    }
}
```

**Critério de aceitação:** H1b é **confirmada** se:
- A curva de Resiliência × D tem um máximo interior (não em D=1 ou D=12).
- D* ∈ [4, 6].
- Resiliência(D*) > 1.2 × Resiliência(D=12).

**Critério de rejeição:** H1b é **refutada** se:
- A curva for monotônica (sempre mais diversidade é melhor, ou sempre pior).
- D* = 1 ou D* = 12 (sem ótimo intermediário).

### Esforço estimado

**1 semana** (pode ser combinado com H1 restrita).

### Riscos

- **Risco principal:** o custo de coordenação pode não crescer com a diversidade no modelo Sylva (se as espécies não trocarem mensagens entre si). Nesse caso, a curva será monotônica e H1b é refutada.
- **Risco secundário:** o número de espécies é limitado a 6 no P0. Testar D > 6 exigiria adicionar espécies ou duplicar funcionalidades. A previsão de D* ∈ [4, 6] é testável dentro do escopo atual.

---

## Conexões com o projeto

| Hipótese | Q | H | E | P0.Od. | Fase |
|---|---|---|---|---|---|
| H1 restrita | Q1 | H1 | E2 | — | Fase 11 (métricas) |
| H1b | Q1 | H1 | E2 | — | Fase 11 (métricas) |

---

## Referências

- May, R.M. (1972) — *Will a large complex system be stable?* [✅ CR `10.1038/238413a0`]
- Ives, A.R. & Carpenter, S.R. (2007) — *Stability and diversity of ecosystems*. [✅ CR `10.1126/science.1133258`]
- Knight, J.C. & Leveson, N.G. (1986) — *An experimental evaluation of the assumption of independence in multiversion programming*. [✅ CR `10.1109/TSE.1986.6312924`]
- Odum, E.P. (1969) — *The strategy of ecosystem development*. [✅ CR `10.1126/science.164.3877.262`]
- Kauffman, S.A. (1993) — *The Origins of Order* (modelo NK).
