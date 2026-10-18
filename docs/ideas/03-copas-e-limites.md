# Copas Adaptativas e Conectividade — Hipóteses Falsificáveis

> **Conexões:** H3 (copas adaptativas), Q3, E8, C7 (borda do caos).
> **Literatura:** Langton 1990; Bertschinger & Natschläger 2004; Şahin 2005; Briscoe & De Wilde 2009.

---

## H3 — Faixa intermediária de conectividade ótima (borda do caos)

### Formulação falsiável

> Existe uma faixa intermediária de conectividade média (ρ_médio ∈ [ρ_min, ρ_max]) que maximiza simultaneamente produtividade e estabilidade; conectividade global (ρ_médio ≈ 1.0, todos veem todos) ou raio fixo baixo (ρ_médio ≈ 0.1) são subótimos.

### Previsões quantitativas

- **Produtividade(ρ intermediário)** > 1.2 × Produtividade(ρ = 1.0) **e** > 1.2 × Produtividade(ρ = 0.1).
- **Variância populacional** (medida de instabilidade) é 30–50% menor na faixa intermediária que nos extremos.
- A faixa intermediária está em ρ_médio ∈ [0.3, 0.6] (chute baseado em Bertschinger & Natschläger 2004 — cálculo temporal complexo só perto da fronteira crítica).
- **Taxa de reorganização** (mudanças de `SuccessionState` por 100 ticks) é ≤ 50% da taxa em ρ = 1.0 (ressonância global).

### Experimento

**Desenho:** E8 (copas adaptativas). Varredura de conectividade:
1. **Global:** ρ = 1.0 (todos os ecóides veem todos).
2. **Adaptativo:** ρ ajusta conforme demanda/custo/sobreposição (proposta §5).
3. **Raio fixo:** ρ = 0.1 (cada ecóide vê apenas 10% dos vizinhos mais próximos).
4. **Desconectado:** ρ = 0.0 (sem comunicação).

**Métricas:**
- `Produtividade` = tarefas completadas / tick.
- `Latência` = ticks médios para completar uma tarefa.
- `Custo_coordenação` = mensagens / tick.
- `Variância_populacional` = desvio padrão do número de ecóides ativos por tick.
- `Taxa_reorganização` = mudanças de `SuccessionState` por 100 ticks.

**Código Rust (sketch):**

```rust
// sylva-crown/src/connectivity_sweep.rs

pub struct ConnectivityExperiment {
    pub world: World,
    pub mode: ConnectivityMode, // Global | Adaptive | Fixed(f64) | Disconnected
}

impl ConnectivityExperiment {
    pub fn run(&mut self, n_ticks: u64) -> ConnectivityReport {
        self.configure_crowns();
        let mut tasks_completed = 0u64;
        let mut total_latency = 0u64;
        let mut messages = 0u64;
        let mut active_population: Vec<u64> = Vec::new();
        let mut reorganizations = 0u64;
        
        for tick in 0..n_ticks {
            let prev_state = self.world.succession_state();
            let (completed, latency, msgs) = self.world.tick_with_metrics();
            tasks_completed += completed;
            total_latency += latency;
            messages += msgs;
            active_population.push(self.world.active_ecoids() as u64);
            if self.world.succession_state() != prev_state {
                reorganizations += 1;
            }
        }
        
        ConnectivityReport {
            mode: self.mode.clone(),
            productivity: tasks_completed as f64 / n_ticks as f64,
            latency: total_latency as f64 / tasks_completed.max(1) as f64,
            coordination_cost: messages as f64 / n_ticks as f64,
            population_variance: variance(&active_population),
            reorganization_rate: reorganizations as f64 / (n_ticks / 100) as f64,
        }
    }

    fn configure_crowns(&mut self) {
        match self.mode {
            ConnectivityMode::Global => {
                for ecoid in self.world.ecoids_mut() {
                    ecoid.crown_radius = f64::INFINITY;
                }
            }
            ConnectivityMode::Fixed(rho) => {
                for ecoid in self.world.ecoids_mut() {
                    ecoid.crown_radius = rho * self.world.avg_distance();
                }
            }
            ConnectivityMode::Adaptive => { /* já implementado na proposta §5 */ }
            ConnectivityMode::Disconnected => {
                for ecoid in self.world.ecoids_mut() {
                    ecoid.crown_radius = 0.0;
                }
            }
        }
    }
}
```

**Python puro (sketch rápido para validar conceito):**

```python
import random
import math

def simulate_connectivity(n_ecoids=50, rho=0.5, n_ticks=1000):
    """Simula conectividade e produtividade."""
    # Posições aleatórias em 2D
    positions = [(random.random(), random.random()) for _ in range(n_ecoids)]
    
    # Matriz de visibilidade: i vê j se distância < raio
    distances = [[math.dist(positions[i], positions[j]) 
                  for j in range(n_ecoids)] for i in range(n_ecoids)]
    max_dist = max(max(row) for row in distances)
    visible = [[distances[i][j] < rho * max_dist for j in range(n_ecoids)] 
               for i in range(n_ecoids)]
    
    # Simular ticks
    tasks_completed = 0
    messages = 0
    active = [True] * n_ecoids
    
    for t in range(n_ticks):
        # Cada ecóide tenta completar uma tarefa
        for i in range(n_ecoids):
            if not active[i]:
                continue
            neighbors = sum(visible[i])
            # Produtividade cresce com vizinhos até um ponto, depois congestiona
            if neighbors == 0:
                p_complete = 0.0  # isolado não completa
            elif neighbors <= 10:
                p_complete = 0.1 * neighbors  # cresce
            else:
                p_complete = 1.0 - 0.02 * (neighbors - 10)  # congestiona
            
            if random.random() < p_complete:
                tasks_completed += 1
            messages += neighbors  # cada vizinho = uma mensagem
    
    productivity = tasks_completed / n_ticks
    coordination = messages / n_ticks
    return productivity, coordination

# Varredura de rho
for rho in [0.0, 0.1, 0.3, 0.5, 0.7, 1.0]:
    prod, coord = simulate_connectivity(rho=rho)
    print(f"rho={rho:.1f}: produtividade={prod:.2f}, custo_coordenação={coord:.2f}")
```

**Critério de aceitação:** H3 é **confirmada** se:
- Existe um ρ* ∈ [0.3, 0.6] onde Produtividade(ρ*) > 1.2 × max(Produtividade(0.1), Produtividade(1.0)).
- Variância_populacional(ρ*) < 0.7 × Variância_populacional(1.0).
- A curva é não-monótonica (tem um máximo interior).

**Critério de rejeição:** H3 é **refutada** se:
- A curva for monotônica (sempre mais conectividade é melhor, ou sempre pior).
- Produtividade(1.0) for a máxima (conectividade global é sempre melhor — Langton não se aplica a MAS com espécies).

### Esforço estimado

**2 semanas.** Requer implementar o mecanismo de copas adaptativas (não existe ainda no código atual) e o motor de varredura.

### Riscos

- **Risco principal:** o resultado pode ser monotônico em MAS com espécies (não em CA homogêneo como Langton). Se conectividade global sempre vencer, H3 é refutada — o que também é informativo (o princípio de Langton não se transfere diretamente).
- **Risco secundário:** o mecanismo de copas adaptativas precisa ser implementado corretamente. A proposta §5 define ρ_i(t+1) = clip[ρ_i(t) + αD_i(t) − βC_i(t) − γO_i(t)], mas os coeficientes α, β, γ precisam ser calibrados.
- **Risco terciário:** o custo de coordenação pode ser difícil de medir no modelo atual (não há contador de mensagens). Precisa ser adicionado.

---

## H3b — O ótimo de conectividade se desloca com a densidade populacional

### Formulação falsiável

> A conectividade média ótima ρ* diminui com o aumento da densidade populacional (mais ecóides por região → menor conectividade ótima, porque o custo de coordenação cresce mais rápido que o benefício).

### Previsões quantitativas

- **ρ*(densidade=30)** > 1.5 × **ρ*(densidade=100)**.
- A relação é aproximadamente ρ* ∝ 1/√densidade (chute baseado em teoria de grafos aleatórios).
- Para densidade > 100, ρ* < 0.3 (sistema precisa de conectividade baixa para evitar congestionamento).

### Experimento

**Desenho:** E8 estendido com varredura de densidade: D ∈ {30, 50, 100, 150} ecóides por região.

**Métricas:**
- `ρ*` — conectividade ótima para cada densidade (medida como o ρ que maximiza Produtividade / Custo_coordenação).
- `Congestionamento` = fracção de ticks onde a latência > 2× a latência média.

**Código Rust (sketch):**

```rust
// sylva-crown/src/density_sweep.rs

pub struct DensitySweep {
    pub world_template: World,
    pub densities: Vec<usize>, // [30, 50, 100, 150]
}

impl DensitySweep {
    pub fn run(&mut self) -> Vec<DensityOptimum> {
        let mut results = Vec::new();
        for &d in &self.densities {
            let mut best_rho = None;
            let mut best_score = f64::NEG_INFINITY;
            
            for rho in [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 1.0] {
                let mut world = self.world_template.clone();
                world.set_density(d);
                world.set_crown_radius(rho);
                
                let report = world.run(2000);
                let score = report.productivity / report.coordination_cost.max(1.0);
                
                if score > best_score {
                    best_score = score;
                    best_rho = Some(rho);
                }
            }
            
            results.push(DensityOptimum {
                density: d,
                optimal_rho: best_rho.unwrap(),
                score: best_score,
            });
        }
        results
    }
}
```

**Critério de aceitação:** H3b é **confirmada** se:
- ρ*(30) > 1.5 × ρ*(100).
- ρ*(150) < 0.5 × ρ*(30).
- A relação é monotônica decrescente (maior densidade → menor ρ*).

**Critério de rejeição:** H3b é **refutada** se:
- ρ* é o mesmo para todas as densidades (não há relação).
- ρ* aumenta com a densidade (relação inversa).

### Esforço estimado

**1 semana** (pode ser combinado com H3).

### Riscos

- **Risco principal:** a densidade pode não afetar o custo de coordenação no modelo (se as mensagens não tiverem custo real). Nesse caso, ρ* será o mesmo para todas as densidades.
- **Risco secundário:** o mundo atual tem apenas 4 regiões e 30–100 ecóides. Testar densidade 150 pode exigir um mundo maior.

---

## Conexões com o projeto

| Hipótese | Q | H | E | P0.Od. | Fase |
|---|---|---|---|---|---|
| H3 | Q3 | H3 | E8 | — | Fase 11 + copas |
| H3b | Q3 | H3 | E8 | — | Fase 11 + copas |

---

## Referências

- Langton, C.G. (1990) — *Computation at the edge of chaos*. [✅ CR `10.1016/0167-2789(90)90064-v`]
- Bertschinger, N. & Natschläger, T. (2004) — *Real-time computation at the edge of chaos in recurrent neural networks*. [✅ CR `10.1162/089976604323057443`]
- Şahin, E. (2005) — *Swarm Intelligence*.
- Briscoe, G. & De Wilde, P. (2009) — *Digital ecosystems*. [✅ CR `10.1145/1643823.1643832`]
