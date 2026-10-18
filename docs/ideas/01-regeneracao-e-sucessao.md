# Regeneração e Sucessão — Hipóteses Falsificáveis

> **Conexões:** H4 (sucessão), Q4, E3, P0.Od.3 (H8 efeito de bordadura).
> **Lacunas:** B1 (sucessão como recuperação), B2 (efeito de bordadura).
> **Literatura:** Connell & Slatyer 1977; Odum p. 403 (sucessão dirigida); Odum p. 250 (ecotono); Scheffer et al. 2001 (transições abruptas).

---

## H4 — Sucessão progressiva restaura função essencial antes da reconstrução monolítica

### Formulação falsiável

> Sob perda súbita de ≥ 50% dos ecóides de uma região, a sucessão por estágios (`BARE → COLONIZING → PIONEER → DEVELOPING → MATURE`) restaura a função essencial da região em **≤ 60% do tempo** necessário para reconstrução monolítica (restauração instantânea de todos os ecóides perdidos).

### Previsões quantitativas

- **T_sucessão** ≤ 0.6 × **T_monolítica**, onde T é o tempo até a função essencial (taxa mínima de observação válida) ser restaurada.
- **T_50%** (tempo até 50% da capacidade) na sucessão ≤ 0.5 × T_50% monolítico.
- A sequência de estados é ordenada: `BARE` não pode transitar diretamente para `MATURE` sem passar por `PIONEER` e `DEVELOPING`.
- **T_100%** (recuperação completa) na sucessão pode ser **maior** que T_100% monolítico — a vantagem é na função essencial, não na capacidade total.

### Experimento

**Desenho:** E3 (perda de região). Dois tratamentos:
1. **Sucessão:** remover 50% dos ecóides, deixar o sistema recuperar naturalmente via colonização de pioneiros.
2. **Monolítico:** remover 50%, restaurar instantaneamente um snapshot completo.

**Métricas:**
- `T_essencial` — tick em que a função essencial (produzir observações válidas acima da taxa mínima) é restaurada.
- `T_50`, `T_90`, `T_100` — ticks para 50%, 90%, 100% da capacidade pré-perturbação.
- `sequencia_estados` — sequência de `SuccessionState` observada.

**Código Rust (sketch):**

```rust
// sylva-succession/src/experiment.rs

pub struct SuccessionExperiment {
    pub world: World,
    pub mode: RecoveryMode, // Succession | Monolithic
    pub disturbance_size: f64, // fração de ecóides removidos (0.5)
}

impl SuccessionExperiment {
    pub fn run(&mut self, max_ticks: u64) -> SuccessionReport {
        self.apply_disturbance();
        let mut report = SuccessionReport::default();
        for tick in 0..max_ticks {
            self.world.tick();
            let capacity = self.world.regional_capacity();
            if report.t_50.is_none() && capacity >= 0.5 {
                report.t_50 = Some(tick);
            }
            if report.t_100.is_none() && capacity >= 1.0 {
                report.t_100 = Some(tick);
            }
            if self.world.function_essential_restored() && report.t_essential.is_none() {
                report.t_essential = Some(tick);
            }
        }
        report
    }

    fn apply_disturbance(&mut self) {
        // Remove 50% dos ecóides da região sensorial
        let victims = self.world.random_ecoids_in_region(
            &RegionId("sensorial".into()),
            self.disturbance_size,
        );
        for v in victims {
            self.world.remove_ecoid(&v);
        }
        if self.mode == RecoveryMode::Monolithic {
            self.world.restore_snapshot(); // restauração instantânea
        }
    }
}
```

**Critério de aceitação:** H4 é **confirmada** se T_sucessão ≤ 0.6 × T_monolítica em ≥ 80% das réplicas (30+ réplicas, sementes pareadas via CRN).

**Critério de rejeição:** H4 é **refutada** se T_sucessão > T_monolítica (sucessão é mais lenta) ou se a diferença não for estatisticamente significativa (p > 0.05).

### Esforço estimado

**2 semanas** (Fase 8: sucessão regional).

### Riscos

- **Risco principal:** se o sistema não tiver uma diferença real entre os dois modos (ex.: se a restauração monolítica é tão rápida quanto a sucessão), H4 é trivialmente falsificada. Isso indicaria que o mecanismo de sucessão não adiciona valor funcional.
- **Risco secundário:** a definição de "função essencial" pode ser arbitrária. Precisa ser definida como taxa mínima de observação válida (não como "todos os ecóides restaurados").
- **Risco terciário:** sem replicação estatística suficiente (Q11), o resultado pode ser ruído.

---

## H4b — Efeito de bordadura (ecotono): diversidade é maior nas fronteiras

### Formulação falsiável

> A diversidade funcional Shannon (D_H) nas fronteiras entre regiões (ecóides a ≤ 2 saltos de distância de uma fronteira inter-regional) é **≥ 30% maior** que no interior das regiões (ecóides a > 2 saltos de qualquer fronteira).

### Previsões quantitativas

- **D_fronteira** ≥ 1.3 × **D_interior**, medida em janelas de 100 ticks, com 50+ réplicas.
- A densidade populacional (ecóides por localidade) também é maior na fronteira: ρ_fronteira ≥ 1.2 × ρ_interior.
- O efeito é **transiente**: após perturbação que elimina uma fronteira, a diversidade na nova fronteira emerge em ≤ 200 ticks.

### Experimento

**Desenho:** Extensão de E3 ou experimento novo. Definir "borda" geometricamente:
- **Borda:** localidades a ≤ 2 saltos (no grafo de enlaces) de uma fronteira inter-regional.
- **Interior:** localidades a > 2 saltos de qualquer fronteira.

**Métricas:**
- `D_H_fronteira` — Shannon das espécies em localidades de borda.
- `D_H_interior` — Shannon das espécies em localidades interiores.
- `rho_fronteira`, `rho_interior` — densidade populacional.

**Código Rust (sketch):**

```rust
// sylva-succession/src/edge_effect.rs

pub struct EdgeEffectMetric {
    pub world: World,
    pub border_locations: Vec<LocationId>, // a ≤ 2 saltos de fronteira
    pub interior_locations: Vec<LocationId>,
}

impl EdgeEffectMetric {
    pub fn compute(&self, tick: u64) -> EdgeEffectReport {
        let border_diversity = self.shannon_diversity(&self.border_locations);
        let interior_diversity = self.shannon_diversity(&self.interior_locations);
        let border_density = self.population_density(&self.border_locations);
        let interior_density = self.population_density(&self.interior_locations);
        EdgeEffectReport {
            tick,
            d_h_border: border_diversity,
            d_h_interior: interior_diversity,
            rho_border: border_density,
            rho_interior: interior_density,
            ratio_diversity: border_diversity / interior_diversity.max(1e-9),
        }
    }

    fn shannon_diversity(&self, locations: &[LocationId]) -> f64 {
        let mut counts: HashMap<SpeciesType, u64> = HashMap::new();
        for loc in locations {
            for ecoid in self.world.ecoids_at(loc) {
                *counts.entry(ecoid.species_type).or_insert(0) += 1;
            }
        }
        let total: u64 = counts.values().sum();
        counts.values()
            .map(|&c| {
                let p = c as f64 / total as f64;
                -p * p.ln()
            })
            .sum()
    }
}
```

**Critério de aceitação:** H8 é **confirmada** se D_fronteira ≥ 1.3 × D_interior em ≥ 70% das janelas de 100 ticks (30+ réplicas).

**Critério de rejeição:** H8 é **refutada** se D_fronteira ≤ D_interior (efeito inverso) ou se a razão não for estatisticamente significativa.

### Esforço estimado

**1 semana** (após Fase 8).

### Riscos

- **Risco principal:** a definição operacional de "borda" pode ser arbitrária. A escolha de "2 saltos" precisa ser justificada (pode ser calibrada a partir do grafo de enlaces).
- **Risco secundário:** o efeito pode ser trivial se as regiões forem muito pequenas (todas as localidades são "borda"). Nesse caso, a hipótese é não-testável no P0 — o mundo precisa ser grande o suficiente para ter interior genuíno.
- **Risco terciário:** sem precedentes literários em sistemas artificiais, o resultado é imprevisível. A vantagem é que qualquer resultado (positivo ou negativo) é uma contribuição.

---

## H4c — Transição abrupta na recuperação: existe um limiar de perturbação

### Formulação falsiável

> Existe um limiar de perturbação W* tal que, para perdas > W* dos ecóides de uma região, o sistema **não recupera** a função essencial em 10.000 ticks (colapso para estado alternativo `DEGRADED` permanente), enquanto para perdas < W*, a recuperação ocorre em < 2.000 ticks.

### Previsões quantitativas

- **W*** existe e está na faixa de **60–80%** de perda de capacidade (chute baseado em Scheffer et al. 2001 — transições abruptas em lagos).
- Para W < W*: recuperação em < 2.000 ticks.
- Para W > W*: estado `DEGRADED` persiste por > 10.000 ticks (efeito prático: colapso).
- **Histerese:** se W aumenta gradualmente até W > W*, o colapso ocorre em W_colapso; se W diminui gradualmente, a recuperação ocorre em W_recuperação < W_colapso (W_recuperação ≤ 0.8 × W_colapso).

### Experimento

**Desenho:** E9 estendido. Varredura de amplitude de perturbação:
1. **Subida:** aumentar W de 0% a 95% em passos de 5%, manter por 2.000 ticks, verificar recuperação.
2. **Descida:** começar em 95%, reduzir em passos de 5%, verificar recuperação.

**Métricas:**
- `W_colapso` — menor W em que o colapso ocorre (subida).
- `W_recuperacao` — maior W em que a recuperação ocorre (descida).
- `histerese_ratio` = W_recuperacao / W_colapso.

**Código Rust (sketch):**

```rust
// sylva-succession/src/threshold.rs

pub struct ThresholdExperiment {
    pub world: World,
    pub w_ascending: Vec<f64>, // [0.0, 0.05, ..., 0.95]
    pub w_descending: Vec<f64>, // [0.95, 0.90, ..., 0.0]
    pub ticks_per_step: u64,   // 2000
}

impl ThresholdExperiment {
    pub fn run(&mut self) -> ThresholdReport {
        let mut w_collapse = None;
        let mut w_recover = None;

        // Subida
        for &w in &self.w_ascending {
            self.apply_disturbance(w);
            self.run_ticks(self.ticks_per_step);
            if self.world.is_collapsed() && w_collapse.is_none() {
                w_collapse = Some(w);
            }
        }

        // Descida (reset do mundo)
        self.world.reset();
        for &w in &self.w_descending {
            self.apply_disturbance(w);
            self.run_ticks(self.ticks_per_step);
            if !self.world.is_collapsed() {
                w_recover = Some(w);
                break; // primeira recuperação
            }
        }

        ThresholdReport {
            w_collapse,
            w_recover,
            histeresis_ratio: w_recover.zip(w_collapse)
                .map(|(r, c)| r / c),
        }
    }
}
```

**Critério de aceitação:** H4c é **confirmada** se W_colapso existe, está em [0.60, 0.85], e histerese_ratio ≤ 0.8.

**Critério de rejeição:** H4c é **refutada** se:
- Não existe limiar (transição suave de recuperação).
- W_colapso > 0.85 (sistema é mais robusto do que previsto).
- histerese_ratio > 1.0 (sem histerese — recuperação ocorre no mesmo limiar do colapso).

### Esforço estimado

**2 semanas** (extensão de E9, Fase 9).

### Riscos

- **Risco principal:** o modelo Sylva pode não exibir bifurcação (transição suave). Nesse caso, H4c é refutada — o que também é um resultado informativo (o sistema é mais robusto do que o modelo de Scheffer prevê).
- **Risco secundário:** a definição de "colapso" precisa ser precisa. Se for muito branda, o colapso nunca ocorre; se for muito estrita, ocorre trivialmente.
- **Risco terciário:** 10.000 ticks podem ser insuficientes para detectar recuperação lenta. O tempo de observação precisa ser calibrado.

---

## Conexões com o projeto

| Hipótese | Q | H | E | P0.Od. | Fase |
|---|---|---|---|---|---|
| H4 | Q4 | H4 | E3 | — | Fase 8 |
| H4b (H8) | Q4 | H8 (novo) | E3 | P0.Od.3 | Fase 8 |
| H4c | Q7 | H9 (implícita) | E9 | — | Fase 9 |

---

## Referências

- Odum, E.P. & Barrett, G.W. — *Fundamentals of Ecology* (5ª ed.), p. 403 (sucessão dirigida), p. 250 (ecotono).
- Connell, J.H. & Slatyer, R.O. (1977) — *Mechanisms of Succession in Natural Communities*. [✅ CR `10.1086/283241`]
- Scheffer, M. et al. (2001) — *Catastrophic shifts in ecosystems*. [✅ CR `10.1038/35098000`]
- May, R.M. (1977) — *Thresholds and breakpoints in ecosystems*. [✅ CR `10.1038/269471a0`]
