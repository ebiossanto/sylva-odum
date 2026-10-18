# Metabolismo e Maturidade — Hipóteses Falsificáveis

> **Conexões:** H2 (reciclagem), H7 (ciclos fechados), P0.Od.1 (P/R), P0.Od.5 (zona ótima), P0.Od.7 (fechamento de ciclos).
> **Lacunas:** B3 (P/R em sistemas computacionais), B4 (tolerância óptima).
> **Literatura:** Odum p. 406 (P/R → 1 na maturidade); Shelford (pp. 169–170); Quadro 9-1 (ciclos abertos → fechados).

---

## H2 — Decompositores reduzem o crescimento de armazenamento

### Formulação falsiável

> Sob carga constante de resíduos, o crescimento de armazenamento com decompositores é **≤ 50%** do crescimento sem decompositores (GC clássico), após 1.000 ticks.

### Previsões quantitativas

- **Armazenamento(t=1000)** com decompositores < 0.5 × **Armazenamento(t=1000)** sem.
- **Taxa de reciclagem** (resíduos processados / resíduos gerados) > 0.6 com decompositores.
- **Tempo até saturação** (armazenamento = 100% da capacidade) com decompositores > 2 × tempo sem decompositores (ou nunca satura).
- A vantagem dos decompositores **cresce com o tempo**: a diferença entre os dois tratamentos aumenta linearmente após 500 ticks.

### Experimento

**Desenho:** E6 (decompositores). Dois tratamentos:
1. **Com decompositores:** resíduos são classificados, deduplicados, comprimidos e reciclados.
2. **Sem decompositores (GC clássico):** resíduos são apenas marcados para exclusão (sem extração de conhecimento).

**Métricas:**
- `Armazenamento(t)` — memória total ocupada por tick.
- `Taxa_reciclagem` — resíduos processados / resíduos gerados por tick.
- `Tempo_saturacao` — tick em que armazenamento = 100% da capacidade.
- `Conhecimento_recuperado` — número de padrões/embeddings extraídos dos resíduos.

**Código Rust (sketch):**

```rust
// sylva-decomposer/src/experiment.rs

pub struct DecomposerExperiment {
    pub world: World,
    pub mode: DecomposerMode, // WithDecomposers | GarbageCollectionOnly
}

impl DecomposerExperiment {
    pub fn run(&mut self, n_ticks: u64) -> DecomposerReport {
        let mut storage_series = Vec::new();
        let mut recycled_total = 0u64;
        let mut waste_total = 0u64;
        let mut saturation_tick = None;
        
        for tick in 0..n_ticks {
            self.world.tick();
            
            // Gerar resíduos (simular carga constante)
            self.world.generate_waste(100); // 100 unidades por tick
            waste_total += 100;
            
            // Processar resíduos
            let recycled = match self.mode {
                DecomposerMode::WithDecomposers => {
                    self.world.decompose_and_recycle()
                }
                DecomposerMode::GarbageCollectionOnly => {
                    self.world.mark_for_deletion()
                }
            };
            recycled_total += recycled;
            
            let storage = self.world.total_storage();
            storage_series.push(storage);
            
            if storage >= self.world.storage_capacity() && saturation_tick.is_none() {
                saturation_tick = Some(tick);
                break;
            }
        }
        
        DecomposerReport {
            mode: self.mode.clone(),
            storage_series,
            recycling_rate: recycled_total as f64 / waste_total as f64,
            saturation_tick,
            knowledge_recovered: self.world.knowledge_extracted(),
        }
    }
}
```

**Critério de aceitação:** H2 é **confirmada** se:
- Armazenamento(t=1000) com decompositores < 0.5 × Armazenamento(t=1000) sem.
- Taxa_reciclagem > 0.6.
- Tempo_saturacao com decompositores > 2 × tempo sem (ou nunca satura).

**Critério de rejeição:** H2 é **refutada** se:
- Armazenamento com decompositores > 0.8 × armazenamento sem (decompositores não ajudam).
- Taxa_reciclagem < 0.3 (decompositores são ineficientes).

### Esforço estimado

**2 semanas** (Fase 6: resíduos e decompositores).

### Riscos

- **Risco principal:** os decompositores podem não ser eficientes o suficiente para justificar seu custo metabólico. Se o custo de processamento exceder o benefício da reciclagem, H2 é refutada.
- **Risco secundário:** a definição de "reciclagem" pode ser arbitrária. Precisa ser operacionalizada como "extração de partes reutilizáveis de resíduos" (ver Proposta §4.3).
- **Risco terciário:** o GC clássico pode ser tão bom quanto os decompositores no modelo (se os resíduos forem simplesmente excluídos sem custo). Nesse caso, H2 é trivialmente refutada.

---

## H7 — Razão de fechamento de ciclos aumenta com a maturidade

### Formulação falsiável

> A fração do trabalho/conhecimento que passa pelo caminho de detritos/reciclagem (em vez de recursos virgens) aumenta de **< 20%** em regiões `BARE` para **> 60%** em regiões `MATURE`.

### Previsões quantitativas

- **Fechamento(BARE)** < 0.2.
- **Fechamento(MATURE)** > 0.6.
- **Fechamento(MATURE)** > 3 × **Fechamento(BARE)**.
- O fechamento aumenta monotonicamente com a maturidade: BARE < COLONIZING < PIONEER < DEVELOPING < MATURE.

### Experimento

**Desenho:** E3 + E6 combinados. Medir o fechamento de ciclos durante a sucessão (BARE → MATURE).

**Métricas:**
- `Fechamento` = trabalho_via_detritos / (trabalho_via_detritos + trabalho_via_recursos_virgens).
- `Trabalho_via_detritos` = tarefas completadas usando componentes extraídos de resíduos.
- `Trabalho_via_recursos_virgens` = tarefas completadas usando recursos novos.

**Código Rust (sketch):**

```rust
// sylva-decomposer/src/cycle_closure.rs

pub struct CycleClosureMetric {
    pub world: World,
}

impl CycleClosureMetric {
    pub fn measure(&self, tick: u64) -> CycleClosureReport {
        let work_via_detritus = self.world.tasks_completed_with_detritus();
        let work_via_virgin = self.world.tasks_completed_with_virgin_resources();
        let total_work = work_via_detritus + work_via_virgin;
        
        CycleClosureReport {
            tick,
            closure_ratio: if total_work > 0 {
                work_via_detritus as f64 / total_work as f64
            } else {
                0.0
            },
            succession_state: self.world.succession_state(),
            work_via_detritus,
            work_via_virgin,
        }
    }
}
```

**Critério de aceitação:** H7 é **confirmada** se:
- Fechamento(BARE) < 0.2.
- Fechamento(MATURE) > 0.6.
- A diferença é estatisticamente significativa (p < 0.05, 30+ réplicas).

**Critério de rejeição:** H7 é **refutada** se:
- Fechamento é o mesmo para todos os estados de sucessão (não há relação com maturidade).
- Fechamento(MATURE) < 0.3 (o sistema não fecha ciclos mesmo na maturidade).

### Esforço estimado

**1 semana** (após Fase 6 e Fase 8).

### Riscos

- **Risco principal:** a definição de "fechamento" pode ser arbitrária. Precisa ser operacionalizada como a fração do trabalho que usa componentes reciclados (ver P0.Od.7).
- **Risco secundário:** o sistema pode não ter suficientes resíduos para alimentar o caminho de detritos na fase BARE (porque não há decompositores ativos no início). Nesse caso, Fechamento(BARE) = 0 trivialmente.

---

## P0.Od.1 — P/R converge para 1 na maturidade (não-trivialmente)

### Formulação falsiável

> A razão P/R (produção / respiração) converge para **1 ± 0.1** em regiões `MATURE` e diverge de 1 em regiões `BARE` (P/R < 0.7 ou P/R > 1.3), **sem que a convergência seja embutida no modelo por construção**.

### Previsões quantitativas

- **|P/R - 1|** < 0.1 em regiões `MATURE` (após 5.000 ticks de sucessão).
- **|P/R - 1|** > 0.3 em regiões `BARE` (iniciais).
- A convergência é **não-trivial**: P/R não é calculado diretamente como uma função do estado de sucessão. P é medido como a taxa de tarefas úteis completadas; R é medido como o custo total de manutenção dos ecóides.
- P/R **distingue regimes**: em um ecossistema sob perturbação crônica, P/R < 1 (heterotrófico); em um ecossistema em recuperação sem perturbação, P/R → 1 (maduro).

### Experimento

**Desenho:** E3 (sucessão). Medir P/R por região ao longo da sucessão.

**Métricas:**
- `P` = tarefas úteis completadas / tick (produção).
- `R` = custo total de manutenção dos ecóides / tick (respiração: energia + compute + memória consumidos).
- `P/R` = P / R.

**Código Rust (sketch):**

```rust
// sylva-metrics/src/p_ratio.rs

pub struct PRatioMetric {
    pub world: World,
}

impl PRatioMetric {
    pub fn measure(&self, tick: u64) -> PRatioReport {
        let p = self.world.useful_tasks_completed_per_tick();
        let r = self.world.maintenance_cost_per_tick();
        
        PRatioReport {
            tick,
            region_id: self.world.region_id(),
            production: p,
            respiration: r,
            ratio: if r > 0 { p / r } else { f64::INFINITY },
            succession_state: self.world.succession_state(),
        }
    }
    
    /// Verifica se a convergência é não-trivial:
    /// P/R não deve ser calculado como função direta de succession_state.
    pub fn verify_non_trivial_convergence(&self, series: &[PRatioReport]) -> bool {
        // A convergência deve emergir das dinâmicas do modelo,
        // não de uma fórmula que mapeia succession_state → P/R.
        // Verificar que P/R varia dentro de cada estado (não é constante).
        let mature_values: Vec<f64> = series.iter()
            .filter(|r| r.succession_state == SuccessionState::Mature)
            .map(|r| r.ratio)
            .collect();
        
        if mature_values.len() < 2 { return false; }
        
        let variance = variance(&mature_values);
        let mean = mature_values.iter().sum::<f64>() / mature_values.len() as f64;
        
        // Se a variância é muito baixa (< 0.01), P/R é constante em MATURE → trivial.
        // Se a variância é razoável (> 0.05), P/R emerge das dinâmicas → não-trivial.
        variance > 0.05
    }
}
```

**Critério de aceitação:** P0.Od.1 é **confirmada** se:
- |P/R - 1| < 0.1 em MATURE.
- |P/R - 1| > 0.3 em BARE.
- A convergência é não-trivial (variância de P/R em MATURE > 0.05).
- P/R distingue regimes (perturbado vs. não perturbado).

**Critério de rejeição:** P0.Od.1 é **refutada** se:
- P/R não converge para 1 em MATURE.
- A convergência é trivial (P/R é constante em MATURE ou é calculado diretamente do estado de sucessão).
- P/R não distingue regimes (é o mesmo sob perturbação e sem perturbação).

### Esforço estimado

**1 semana** (após Fase 8).

### Riscos

- **Risco principal:** a convergência pode ser trivial se o modelo for construído de tal forma que P/R → 1 automaticamente (ex.: se a produção e a respiração forem proporcionais por construção). A verificação de não-trivialidade é essencial.
- **Risco secundário:** a definição de "produção" e "respiração" pode ser arbitrária. Precisa ser alinhada com Odum (P = biomassa produzida; R = respiração total do ecossistema).

---

## P0.Od.5 — Zona ótima de tolerância prevê extinções

### Formulação falsiável

> A posição da zona ótima de tolerância relativa ao ambiente típico prevê extinções: espécies com zona ótima deslocada para ambientes **mais ricos** que o típico extinguem-se sob escassez, enquanto espécies com zona ótima deslocada para ambientes **mais pobres** que o típico extinguem-se sob abundância.

### Previsões quantitativas

- **Taxa_extinção(zona ótima deslocada para rico, sob escassez)** > 2 × **Taxa_extinção(zona ótima centrada)**.
- **Taxa_extinção(zona ótima deslocada para pobre, sob abundância)** > 2 × **Taxa_extinção(zona ótima centrada)**.
- A zona ótima é uma **faixa** (não um ponto): a aptidão é máxima dentro da faixa `[optimal_min, optimal_max]` e decai gradualmente fora dela.
- O `stress_level` deve punir excesso simetricamente em **todas as dimensões** (energia, compute, memória) — não apenas em energia como no código atual.

### Experimento

**Desenho:** E9 estendido. Variar a posição da zona ótima por espécie e medir extinções sob diferentes regimes ambientais.

**Métricas:**
- `Taxa_extinção` = espécies extintas / total de espécies, por regime ambiental.
- `Zona_ótima` = [optimal_min, optimal_max] por dimensão (energia, compute, memória).
- `Stress_level` = 0.0 (dentro da zona ótima) a 1.0 (fora dos limites de tolerância).

**Código Rust (modificação do tolerance.rs atual):**

```rust
// sylva-ecoid/tolerance.rs — correção P0.Od.5

pub struct ToleranceProfile {
    pub species_type: SpeciesType,
    pub min_energy: u64,
    pub max_energy: u64,
    pub min_compute: u64,
    pub max_compute: u64,
    pub min_memory: u64,
    pub max_memory: u64,
    // NOVO: zona ótima
    pub optimal_min_energy: u64,
    pub optimal_max_energy: u64,
    pub optimal_min_compute: u64,
    pub optimal_max_compute: u64,
    pub optimal_min_memory: u64,
    pub optimal_max_memory: u64,
    // ...
}

impl ToleranceProfile {
    /// Calcula aptidão (0.0 a 1.0) com zona ótima gradual.
    pub fn fitness(&self, energy: u64, compute: u64, memory: u64) -> f64 {
        let e_fit = Self::fitness_1d(
            energy, 
            self.optimal_min_energy, self.optimal_max_energy,
            self.min_energy, self.max_energy
        );
        let c_fit = Self::fitness_1d(
            compute,
            self.optimal_min_compute, self.optimal_max_compute,
            self.min_compute, self.max_compute
        );
        let m_fit = Self::fitness_1d(
            memory,
            self.optimal_min_memory, self.optimal_max_memory,
            self.min_memory, self.max_memory
        );
        (e_fit + c_fit + m_fit) / 3.0
    }
    
    /// Aptidão unidimensional: 1.0 dentro da zona ótima, decaindo gradualmente fora.
    fn fitness_1d(value: u64, opt_min: u64, opt_max: u64, abs_min: u64, abs_max: u64) -> f64 {
        if value >= opt_min && value <= opt_max {
            1.0 // dentro da zona ótima
        } else if value < opt_min {
            // Decai de 1.0 a 0.0 entre abs_min e opt_min
            if value <= abs_min { 0.0 } else {
                (value - abs_min) as f64 / (opt_min - abs_min) as f64
            }
        } else {
            // Decai de 1.0 a 0.0 entre opt_max e abs_max
            if value >= abs_max { 0.0 } else {
                (abs_max - value) as f64 / (abs_max - opt_max) as f64
            }
        }
    }
    
    /// Stress level corrigido: pune excesso simetricamente em todas as dimensões.
    pub fn stress_level(&self, energy: u64, compute: u64, memory: u64) -> f64 {
        let e_stress = Self::stress_1d(energy, self.min_energy, self.max_energy);
        let c_stress = Self::stress_1d(compute, self.min_compute, self.max_compute);
        let m_stress = Self::stress_1d(memory, self.min_memory, self.max_memory);
        (e_stress + c_stress + m_stress) / 3.0
    }
    
    fn stress_1d(value: u64, min: u64, max: u64) -> f64 {
        if value < min {
            1.0 // abaixo do mínimo = stress máximo
        } else if value > max {
            // Punir excesso proporcionalmente
            ((value - max) as f64 / max as f64).min(1.0)
        } else {
            0.0 // dentro dos limites = sem stress
        }
    }
}
```

**Critério de aceitação:** P0.Od.5 é **confirmada** se:
- Taxa_extinção com zona ótima deslocada > 2 × taxa com zona ótima centrada.
- O `stress_level` trata min/max simetricamente em todas as dimensões.
- Indivíduos na zona ótima têm aptidão máxima (1.0).

**Critério de rejeição:** P0.Od.5 é **refutada** se:
- A posição da zona ótima não correlaciona com extinção (é irrelevante).
- O `stress_level` continua punindo excesso apenas em energia.

### Esforço estimado

**1 semana** (correção direta em `sylva-ecoid/tolerance.rs`, Fase 2 já concluída).

### Riscos

- **Risco principal:** a hipótese pode ser trivial — a curva de aptidão é imposta pelo modelador, então o resultado é esperado. A solução é mostrar que a **posição** da zona ótima relativa ao ambiente típico prevê extinções, não apenas que a curva existe.
- **Risco secundário:** o código atual de `stress_level` já pune excesso em energia (ver tolerance.rs linha 38-40), mas não em compute/memória. A correção é necessária mas simples.

---

## Conexões com o projeto

| Hipótese | Q | H | E | P0.Od. | Fase |
|---|---|---|---|---|---|
| H2 | Q2 | H2 | E6 | — | Fase 6 |
| H7 | Q2 | H7 | E3 + E6 | P0.Od.7 | Fase 6 + 8 |
| P0.Od.1 | Q2 | H7 | E3 | P0.Od.1 | Fase 8 |
| P0.Od.5 | Q7 | H9 (implícita) | E9 | P0.Od.5 | Fase 2 (correção) |

---

## Referências

- Odum, E.P. & Barrett, G.W. — *Fundamentals of Ecology* (5ª ed.), p. 406 (P/R → 1 na maturidade).
- Odum, E.P. & Barrett, G.W. — *Fundamentals de Ecologia* (6ª ed., pt-BR), pp. 169–170 (Shelford: zona ótima).
- Odum, E.P. & Barrett, G.W. — Quadro 9-1 (ciclos abertos → fechados na maturidade).
- GC Handbook 2023 — comparação com garbage collection clássico.
