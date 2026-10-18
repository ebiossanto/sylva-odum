# Pendências e Dinâmicas Temporais — Hipóteses Falsificáveis

> **Conexões:** H5 (escalas temporais), H6 (descarte adaptativo), H9 (limiares/histerese), Q5, Q6, Q7, E1, E5, E9.
> **Literatura:** Rinaldi & Scheffer 2000 (bifurcação lenta-rápida); Babcock et al. 2004 (load shedding); Scheffer et al. 2001 (transições abruptas); Bak et al. 1987 (criticalidade auto-organizada).

---

## H5 — Separação de escalas temporais reduz oscilações de baixa frequência

### Formulação falsiável

> Sob perturbações periódicas (carga variando a cada 100 ticks), a amplitude das oscilações de baixa frequência (período > 100 ticks) é **≤ 50%** da amplitude sem separação de escalas (micélio lento desabilitado).

### Previsões quantitativas

- **Amplitude(freq < 0.01)** com separação de escalas < 0.5 × amplitude sem separação.
- O **espectro de potência** mostra um pico reduzido na faixa de baixa frequência (< 0.01 Hz equivalente) quando o micélio lento está ativo.
- O **tempo até convergência** após uma perturbação é ≤ 70% do tempo sem separação de escalas.
- A **taxa de reorganização** (mudanças de `SuccessionState` por 100 ticks) é ≤ 50% da taxa sem separação de escalas.

### Experimento

**Desenho:** E5 (micélio e anti-entropia). Dois tratamentos:
1. **Com separação de escalas:** micélio lento (taxa de adaptação ε = 0.01) + processos rápidos (folhas, tarefas).
2. **Sem separação de escalas:** micélio rápido (ε = 1.0, adapta a cada tick) ou desabilitado.

**Métricas:**
- `Amplitude_baixa_frequência` — amplitude das oscilações com período > 100 ticks.
- `Espectro_potência` — FFT da série temporal de capacidade do sistema.
- `Tempo_convergencia` — ticks até o sistema estabilizar após perturbação.
- `Taxa_reorganização` — mudanças de `SuccessionState` por 100 ticks.

**Código Rust (sketch):**

```rust
// sylva-mycelium/src/timescale.rs

pub struct TimescaleExperiment {
    pub world: World,
    pub epsilon: f64, // taxa de adaptação do micélio: 0.01 (lento) a 1.0 (rápido)
}

impl TimescaleExperiment {
    pub fn run(&mut self, n_ticks: u64) -> TimescaleReport {
        let mut capacity_series = Vec::new();
        let mut reorganizations = 0u64;
        let mut prev_state = self.world.succession_state();
        
        for tick in 0..n_ticks {
            // Perturbação periódica a cada 100 ticks
            if tick % 100 == 0 {
                self.world.apply_periodic_disturbance(0.2);
            }
            
            self.world.tick_with_mycelium_epsilon(self.epsilon);
            capacity_series.push(self.world.total_capacity());
            
            if self.world.succession_state() != prev_state {
                reorganizations += 1;
                prev_state = self.world.succession_state();
            }
        }
        
        // Espectro de potência (FFT simplificada)
        let spectrum = Self::compute_spectrum(&capacity_series);
        let low_freq_amplitude = spectrum.band_power(0.0, 0.01);
        
        // Tempo até convergência (últimos 10% da série)
        let convergence_start = (n_ticks as f64 * 0.9) as u64;
        let converged = capacity_series[convergence_start as usize..]
            .iter()
            .all(|&c| (c - capacity_series.last().unwrap()).abs() < 0.05);
        
        TimescaleReport {
            epsilon: self.epsilon,
            low_freq_amplitude,
            convergence_time: if converged { n_ticks } else { 0 },
            reorganization_rate: reorganizations as f64 / (n_ticks / 100) as f64,
            spectrum,
        }
    }
    
    fn compute_spectrum(series: &[f64]) -> PowerSpectrum {
        // Implementação de FFT ou análise de frequência simplificada
        // Para o P0, pode usar uma análise de autocorrelação
        unimplemented!("FFT ou análise de frequência")
    }
}
```

**Python puro (sketch rápido para validar conceito):**

```python
import random
import math

def simulate_oscillation(epsilon, n_ticks=10000, period=100):
    """Simula oscilação com e sem separação de escalas."""
    capacity = 1.0
    mycelium_state = 1.0  # estado lento do micélio
    capacities = []
    
    for t in range(n_ticks):
        # Perturbação periódica
        disturbance = 0.2 if t % period == 0 else 0.0
        
        # Processo rápido (folhas/tarefas)
        fast_response = disturbance * 0.5
        
        # Processo lento (micélio) — adapta com taxa epsilon
        mycelium_state += epsilon * (capacity - mycelium_state)
        slow_response = (mycelium_state - capacity) * 0.1
        
        # Nova capacidade
        capacity = capacity - fast_response + slow_response + random.gauss(0, 0.01)
        capacity = max(0.0, min(1.0, capacity))
        capacities.append(capacity)
    
    # Amplitude de baixa frequência (média móvel de 100 ticks)
    window = 100
    moving_avg = [sum(capacities[max(0,i-window):i])/window for i in range(window, len(capacities))]
    amplitude = max(moving_avg) - min(moving_avg)
    return amplitude

# Teste: separação de escalas reduz amplitude?
for eps in [1.0, 0.1, 0.01]:
    amp = simulate_oscillation(eps)
    print(f"epsilon={eps:.2f}: amplitude_baixa_freq={amp:.4f}")
```

**Critério de aceitação:** H5 é **confirmada** se:
- Amplitude_baixa_frequência(ε=0.01) < 0.5 × amplitude(ε=1.0).
- Tempo_convergencia(ε=0.01) < 0.7 × tempo_convergencia(ε=1.0).
- Taxa_reorganização(ε=0.01) < 0.5 × taxa(ε=1.0).

**Critério de rejeição:** H5 é **refutada** se:
- A amplitude é a mesma para todos os valores de ε (a separação de escalas não importa).
- A amplitude com ε=0.01 é maior que com ε=1.0 (separação de escalas piora).

### Esforço estimado

**2 semanas** (Fase 7: micélio e anti-entropia).

### Riscos

- **Risco principal:** o sistema pode não exibir oscilações de baixa frequência no modelo (se for muito estável). Nesse caso, H5 é não-testável.
- **Risco secundário:** a medição do espectro de potência requer uma FFT ou análise de frequência. Para o P0, pode ser simplificada para uma análise de autocorrelação ou média móvel.
- **Risco terciário:** o micélio lento pode não ter um efeito real no modelo se os processos rápidos forem dominantes.

---

## H6 — Descarte adaptativo preserva funções críticas melhor que shedding uniforme

### Formulação falsiável

> Sob perturbação (vento = aumento de carga), o descarte adaptativo de folhas preserva **≥ 80%** das funções críticas, enquanto o shedding uniforme (descarte aleatório) preserva **≤ 60%**.

### Previsões quantitativas

- **Funções_críticas_preservadas(adaptativo)** ≥ 0.8.
- **Funções_críticas_preservadas(uniforme)** ≤ 0.6.
- **Integral_perda(adaptativo)** < 0.5 × **Integral_perda(uniforme)** (área sob a curva de perda de capacidade).
- O descarte adaptativo é **não-linear**: quando as folhas de baixo valor já foram descartadas, o mesmo vento produz menos quedas (saturação natural).
- **Tempo_recuperação(adaptativo)** < 0.7 × **tempo_recuperação(uniforme)**.

### Experimento

**Desenho:** E1 (vento e queda de folhas). Dois tratamentos:
1. **Adaptativo:** folhas com menor utilidade e maior sensibilidade ao vento são descartadas primeiro (proposta §6: Z_ℓ(t) = αW(t)s_ℓ + βa_ℓ + γc_ℓ − δu_ℓ − εk_ℓ).
2. **Uniforme:** folhas são descartadas aleatoriamente, independentemente da utilidade.

**Métricas:**
- `Funções_críticas_preservadas` — fração das funções críticas (redundância ≥ R_min) que permanecem ativas.
- `Integral_perda` — ∫(capacidade_total − capacidade_essencial) dt.
- `Tempo_recuperação` — ticks até 95% da capacidade pré-perturbação.
- `Saturação_descarte` — taxa de descarte cai para < 10% do máximo quando as folhas vulneráveis já caíram.

**Código Rust (sketch):**

```rust
// sylva-leaf/src/shedding.rs

pub struct SheddingExperiment {
    pub world: World,
    pub mode: SheddingMode, // Adaptive | Uniform
}

impl SheddingExperiment {
    pub fn run(&mut self, wind_intensity: f64, n_ticks: u64) -> SheddingReport {
        let pre_critical = self.world.critical_functions_count();
        let mut capacity_loss_integral = 0.0;
        let mut shedding_rate_series = Vec::new();
        let mut time_to_recover = None;
        
        for tick in 0..n_ticks {
            self.world.set_wind(wind_intensity);
            let shed = match self.mode {
                SheddingMode::Adaptive => self.world.adaptive_shedding(),
                SheddingMode::Uniform => self.world.uniform_shedding(),
            };
            shedding_rate_series.push(shed);
            
            self.world.tick();
            
            let critical_now = self.world.critical_functions_count();
            let loss = (pre_critical.saturating_sub(critical_now)) as f64 
                      / pre_critical.max(1) as f64;
            capacity_loss_integral += loss;
            
            if time_to_recover.is_none() && critical_now >= pre_critical {
                time_to_recover = Some(tick);
            }
        }
        
        SheddingReport {
            mode: self.mode.clone(),
            critical_preserved: self.world.critical_functions_count() as f64 
                               / pre_critical.max(1) as f64,
            loss_integral: capacity_loss_integral,
            time_to_recover,
            shedding_saturation: Self::detect_saturation(&shedding_rate_series),
        }
    }
    
    fn detect_saturation(series: &[u64]) -> bool {
        // Detecta se a taxa de descarte caiu para < 10% do máximo
        // quando as folhas vulneráveis já foram descartadas
        let max_rate = series.iter().max().copied().unwrap_or(1);
        let later_rate = series[series.len()*9/10..].iter().sum::<u64>() 
                        / (series.len()/10).max(1) as u64;
        later_rate < max_rate / 10
    }
}
```

**Python puro (sketch rápido):**

```python
import random

def simulate_shedding(n_leaves=20, critical_fraction=0.3, wind=1.0, mode='adaptive'):
    """Simula descarte adaptativo vs uniforme."""
    # Folhas: (utilidade, sensibilidade, custo, idade)
    leaves = [(random.uniform(0, 1), random.uniform(0, 1), 
               random.uniform(0.1, 1.0), 0) for _ in range(n_leaves)]
    critical = set(random.sample(range(n_leaves), int(n_leaves * critical_fraction)))
    
    preserved_critical = 0
    total_shed = 0
    
    for tick in range(100):
        if mode == 'adaptive':
            # Descarta folhas com maior pressão de abscisão
            pressures = [(wind * s + 0.1 * c - 0.5 * u, i) 
                        for i, (u, s, c, a) in enumerate(leaves)]
            pressures.sort(reverse=True)
            to_shed = [i for _, i in pressures[:5]]  # descarta 5 piores
        else:
            # Descarta aleatoriamente
            to_shed = random.sample(range(n_leaves), min(5, n_leaves))
        
        for i in to_shed:
            if i < len(leaves):
                leaves[i] = None
                total_shed += 1
        
        # Conta funções críticas preservadas
        preserved_critical = sum(1 for i in critical if i < len(leaves) and leaves[i] is not None)
        
        # Recria folhas (simulando regeneração)
        for i in range(len(leaves)):
            if leaves[i] is None:
                leaves[i] = (random.uniform(0, 1), random.uniform(0, 1), 
                            random.uniform(0.1, 1.0), 0)
    
    return preserved_critical / len(critical), total_shed

# Teste
for mode in ['adaptive', 'uniform']:
    preserved, shed = simulate_shedding(mode=mode)
    print(f"{mode}: funções_críticas_preservadas={preserved:.2f}, total_descartado={shed}")
```

**Critério de aceitação:** H6 é **confirmada** se:
- Funções_críticas_preservadas(adaptativo) ≥ 0.8.
- Funções_críticas_preservadas(uniforme) ≤ 0.6.
- Integral_perda(adaptativo) < 0.5 × integral(uniforme).
- Saturação detectada (a taxa de descarte cai quando as folhas vulneráveis já caíram).

**Critério de rejeição:** H6 é **refutada** se:
- Funções_críticas_preservadas(adaptativo) < funções_críticas_preservadas(uniforme) (adaptativo é pior).
- Não há diferença significativa entre os dois modos (p > 0.05).

### Esforço estimado

**1–2 semanas** (Fase 5: folhas e perturbação de vento).

### Riscos

- **Risco principal:** o descarte adaptativo pode não ser melhor que o uniforme se as funções críticas forem raras (se a maioria das folhas for crítica, qualquer descarte prejudica). A proporção de folhas críticas precisa ser calibrada (30% é um chute razoável).
- **Risco secundário:** a métrica de "função crítica" depende da definição de `R_min` (redundância mínima). Se `R_min` for muito alto, todas as funções são críticas; se for muito baixo, nenhuma é.
- **Risco terciário:** sem o suporte de Babcock et al. 2004 (load shedding), H6 seria uma lacuna genuína. Com o suporte, é o cruzamento mais publicável (C3).

---

## H9 — Limiar de perturbação com histerese

### Formulação falsiável

> Existe um limiar de perturbação W* tal que, para W > W*, o sistema **não recupera** (estado alternativo `DEGRADED` permanente), e a recuperação só ocorre quando W reduz para W** < W* (histerese), com W** ≤ 0.8 × W*.

### Previsões quantitativas

- **W*** existe e está na faixa de **60–80%** de perda de capacidade (chute baseado em Scheffer et al. 2001).
- Para W < W*: recuperação em < 2.000 ticks.
- Para W > W*: estado `DEGRADED` persiste por > 10.000 ticks.
- **W** ≤ 0.8 × W*** (histerese: recuperação ocorre em um limiar menor que o colapso).
- A distribuição de tempos de recuperação tem **caudas pesadas** (Bak et al. 1987): a mediana é < 1.000 ticks, mas o p95 é > 5.000 ticks.

### Experimento

**Desenho:** E9 (mudança climática). Varredura de amplitude com subida e descida:
1. **Subida:** W = 0%, 5%, 10%, ..., 95%. Manter por 2.000 ticks, verificar recuperação.
2. **Descida:** W = 95%, 90%, ..., 0%. Manter por 2.000 ticks, verificar recuperação.

**Métricas:**
- `W_colapso` — menor W em que o colapso ocorre (subida).
- `W_recuperacao` — maior W em que a recuperação ocorre (descida).
- `histerese_ratio` = W_recuperacao / W_colapso.
- `distribuicao_tempo_recuperacao` — percentis (p50, p90, p95) do tempo de recuperação.

**Código Rust (sketch):**

```rust
// sylva-scenarios/src/hysteresis.rs

pub struct HysteresisExperiment {
    pub world: World,
    pub w_ascending: Vec<f64>,
    pub w_descending: Vec<f64>,
    pub ticks_per_step: u64,
}

impl HysteresisExperiment {
    pub fn run(&mut self) -> HysteresisReport {
        let mut w_collapse = None;
        let mut w_recover = None;
        let mut recovery_times = Vec::new();
        
        // Subida
        for &w in &self.w_ascending {
            self.world.reset();
            self.apply_disturbance(w);
            let recovered = self.run_and_check_recovery(self.ticks_per_step);
            if !recovered && w_collapse.is_none() {
                w_collapse = Some(w);
            }
        }
        
        // Descida
        for &w in &self.w_descending {
            self.world.reset();
            self.apply_disturbance(w);
            if let Some(t) = self.run_and_measure_recovery(self.ticks_per_step) {
                recovery_times.push(t);
                w_recover = Some(w);
                break;
            }
        }
        
        HysteresisReport {
            w_collapse,
            w_recover,
            histeresis_ratio: w_recover.zip(w_collapse).map(|(r, c)| r / c),
            recovery_time_percentiles: Self::percentiles(&recovery_times, &[50, 90, 95]),
        }
    }
    
    fn run_and_check_recovery(&mut self, max_ticks: u64) -> bool {
        for tick in 0..max_ticks {
            self.world.tick();
            if self.world.is_recovered() {
                return true;
            }
        }
        false
    }
    
    fn run_and_measure_recovery(&mut self, max_ticks: u64) -> Option<u64> {
        for tick in 0..max_ticks {
            self.world.tick();
            if self.world.is_recovered() {
                return Some(tick);
            }
        }
        None
    }
}
```

**Critério de aceitação:** H9 é **confirmada** se:
- W_colapso existe e está em [0.60, 0.85].
- W_recuperacao ≤ 0.8 × W_colapso.
- A distribuição de tempos de recuperação tem caudas pesadas (p95 > 5 × p50).

**Critério de rejeição:** H9 é **refutada** se:
- Não existe limiar (transição suave).
- W_colapso > 0.85 (sistema é mais robusto que o previsto).
- histerese_ratio > 1.0 (sem histerese).
- A distribuição de tempos de recuperação é gaussiana (sem caudas pesadas).

### Esforço estimado

**2 semanas** (extensão de E9, Fase 9).

### Riscos

- **Risco principal:** o modelo pode não exibir histerese (transição reversível). Nesse caso, H9 é refutada — o sistema é mais simples que o modelo de Scheffer.
- **Risco secundário:** a definição de "recuperação" e "colapso" precisa ser precisa. Se for muito branda, o colapso nunca ocorre; se for muito estrita, ocorre trivialmente.
- **Risco terciário:** a varredura de amplitude com subida e descida pode ser cara computacionalmente (cada passo requer 2.000+ ticks). Otimizar com passos adaptativos (mais passos perto do limiar).

---

## Conexões com o projeto

| Hipótese | Q | H | E | P0.Od. | Fase |
|---|---|---|---|---|---|
| H5 | Q5 | H5 | E5 | — | Fase 7 |
| H6 | Q6 | H6 | E1 | — | Fase 5 |
| H9 | Q7 | H9 (implícita) | E9 | — | Fase 9 |

---

## Referências

- Rinaldi, S. & Scheffer, M. (2000) — *Geometric analysis of ecological models with slow and fast variables*. [✅ CR `10.1007/s100210000045`]
- Babcock, B. et al. (2004) — *Load shedding for overload control*. [✅ CR `10.1109/ICDE.2004.1320010`]
- Scheffer, M. et al. (2001) — *Catastrophic shifts in ecosystems*. [✅ CR `10.1038/35098000`]
- Bak, P. et al. (1987) — *Self-organized criticality*. [✅ CR `10.1103/PhysRevLett.59.381`]
- May, R.M. (1977) — *Thresholds and breakpoints in ecosystems*. [✅ CR `10.1038/269471a0`]
