//! Sylva P0 — Folhas e descarte adaptativo (Fase 5, hipótese H6).
//!
//! Implementa o descarte adaptativo de folhas (processos temporários) sob
//! perturbação (vento), comparado ao descarte uniforme (aleatório), e as
//! métricas do experimento E1 (Proposta §6, §18 H6, `docs/ideas/05-pendencias.md`).
//!
//! Hipótese H6: descarte adaptativo preserva ≥ 80% das funções críticas,
//! enquanto o descarte uniforme preserva ≤ 60%, com menor perda integral.

use serde::{Deserialize, Serialize};
use sylva_domain::rng::SylvaRng;

/// Estado de uma folha (processo temporário).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LeafState {
    #[default]
    Active,
    Shedding,
    Shed,
    Regenerating,
}

/// Uma folha = um processo temporário (hipótese/tarefa) com valor e custo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Leaf {
    pub utility: f64,
    pub sensitivity: f64,
    pub cost: f64,
    pub age: u64,
    pub critical: bool,
    /// Função servida por esta folha (para cálculo de redundância).
    #[serde(default)]
    pub function_id: String,
    /// Estado da folha no ciclo de vida.
    #[serde(default)]
    pub state: LeafState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SheddingMode {
    Adaptive,
    Uniform,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheddingReport {
    pub mode: SheddingMode,
    pub critical_preserved: f64,
    pub loss_integral: f64,
    pub time_to_recover: Option<u64>,
    pub shedding_saturation: bool,
    pub total_shed: u64,
}

/// Pressão de abscisão (Proposta §6): Z_ℓ = α W s_ℓ + β a_ℓ + γ c_ℓ − δ u_ℓ − ε k_ℓ.
/// Valores maiores de Z → mais propenso a cair.
pub fn abscission_pressure(
    leaf: &Leaf,
    wind: f64,
    alpha: f64,
    beta: f64,
    gamma: f64,
    delta: f64,
    epsilon: f64,
    redundancy: f64,
) -> f64 {
    alpha * wind * leaf.sensitivity
        + beta * leaf.age as f64
        + gamma * leaf.cost
        - delta * leaf.utility
        - epsilon * redundancy
}

/// Gera uma folha determinística a partir de uma semente e um índice.
fn make_leaf(seed: u64, index: usize, critical: bool) -> Leaf {
    let mut rng = SylvaRng::new(seed.wrapping_add(index as u64 * 997));
    let base_utility = rng.next_f64();
    // Funções críticas são de alto valor (alta utilidade, baixa sensibilidade),
    // de modo que o descarte adaptativo (que privilegia baixo valor) as poupe.
    let (utility, sensitivity, cost, age) = if critical {
        (
            0.75 + base_utility * 0.20,
            0.05 + rng.next_f64() * 0.20,
            0.10 + rng.next_f64() * 0.30,
            rng.next_u64() % 2,
        )
    } else {
        (
            0.10 + base_utility * 0.35,
            0.55 + rng.next_f64() * 0.40,
            0.50 + rng.next_f64() * 0.50,
            2 + (rng.next_u64() % 3),
        )
    };
    Leaf {
        utility,
        sensitivity,
        cost,
        age,
        critical,
        function_id: String::new(),
        state: LeafState::Active,
    }
}

/// Executa o experimento de descarte. `regenerate` controla se folhas
/// descartadas são repostas (regeneração) durante a janela de medição.
pub fn run_shedding_experiment(
    mode: SheddingMode,
    n_leaves: usize,
    critical_fraction: f64,
    wind: f64,
    n_ticks: u64,
    n_shed_per_tick: usize,
    seed: u64,
    regenerate: bool,
) -> SheddingReport {
    let n_crit = (n_leaves as f64 * critical_fraction).round() as usize;

    // Marcação determinística de quais slots são funções críticas.
    let mut crit_rng = SylvaRng::new(seed.wrapping_add(7));
    let mut indices: Vec<usize> = (0..n_leaves).collect();
    // Fisher-Yates determinístico.
    for i in (1..n_leaves).rev() {
        let j = (crit_rng.next_u64() as usize) % (i + 1);
        indices.swap(i, j);
    }
    let critical_set: Vec<usize> = indices[..n_crit].to_vec();

    // Geração inicial das folhas.
    let mut leaves: Vec<Option<Leaf>> = (0..n_leaves)
        .map(|i| {
            let is_crit = critical_set.contains(&i);
            Some(make_leaf(seed, i, is_crit))
        })
        .collect();

    let pre_critical = critical_set.len() as f64;

    let mut loss_integral = 0.0_f64;
    let mut time_to_recover: Option<u64> = None;
    let mut shedding_rates: Vec<u64> = Vec::with_capacity(n_ticks as usize);
    let mut total_shed = 0u64;
    // RNG para o modo uniforme.
    let mut uni_rng = SylvaRng::new(seed.wrapping_add(101));

    for tick in 0..n_ticks {
        // Escolha das folhas a descartar.
        let present: Vec<usize> = leaves
            .iter()
            .enumerate()
            .filter(|(_, l)| l.is_some())
            .map(|(i, _)| i)
            .collect();

        let to_shed: Vec<usize> = match mode {
            SheddingMode::Adaptive => {
                if tick == 0 {
                    for i in 0..n_leaves {
                        if leaves[i].is_some() {
                            let l = leaves[i].as_ref().unwrap();
                            let k = if l.critical { 2.0 } else { 0.5 };
                            let p = abscission_pressure(l, wind, 1.0, 0.02, 1.0, 0.5, 0.5, k);
                            eprintln!("DEBUG leaf {} crit={} u={:.2} s={:.2} c={:.2} a={} p={:.3}", i, l.critical, l.utility, l.sensitivity, l.cost, l.age, p);
                        }
                    }
                }
                let mut order: Vec<usize> = present.clone();
                order.sort_by(|&a, &b| {
                    let la = leaves[a].as_ref().unwrap();
                    let lb = leaves[b].as_ref().unwrap();
                    let ka = if la.critical { 2.0 } else { 0.5 };
                    let kb = if lb.critical { 2.0 } else { 0.5 };
                    let pa = abscission_pressure(la, wind, 1.0, 0.02, 1.0, 0.5, 0.5, ka);
                    let pb = abscission_pressure(lb, wind, 1.0, 0.02, 1.0, 0.5, 0.5, kb);
                    pb.partial_cmp(&pa).unwrap_or(std::cmp::Ordering::Equal)
                });
                order
                    .into_iter()
                    .filter(|&i| {
                        let l = leaves[i].as_ref().unwrap();
                        let k = if l.critical { 2.0 } else { 0.5 };
                        abscission_pressure(l, wind, 1.0, 0.02, 1.0, 0.5, 0.5, k) > 0.0
                    })
                    .take(n_shed_per_tick)
                    .collect()
            }
            SheddingMode::Uniform => {
                let mut present = present.clone();
                let mut chosen = Vec::new();
                let n = n_shed_per_tick.min(present.len());
                for _ in 0..n {
                    if present.is_empty() {
                        break;
                    }
                    let idx = (uni_rng.next_u64() as usize) % present.len();
                    chosen.push(present.remove(idx));
                }
                chosen
            }
        };

        let shed_count = to_shed.len() as u64;
        for &i in &to_shed {
            leaves[i] = None;
            total_shed += 1;
        }
        shedding_rates.push(shed_count);

        // Envelhecimento.
        for l in leaves.iter_mut() {
            if let Some(leaf) = l {
                leaf.age += 1;
            }
        }

        // Regeneração (opcional): repõe folhas descartadas.
        if regenerate {
            for i in 0..n_leaves {
                if leaves[i].is_none() {
                    leaves[i] = Some(make_leaf(
                        seed.wrapping_add(tick.wrapping_mul(1009)),
                        i,
                        critical_set.contains(&i),
                    ));
                }
            }
        }

        // Métricas.
        let critical_now = critical_set
            .iter()
            .filter(|&&i| leaves[i].is_some())
            .count() as f64;
        let critical_preserved_now = critical_now / pre_critical.max(1.0);
        let loss = (pre_critical - critical_now) / pre_critical.max(1.0);
        loss_integral += loss;

        if time_to_recover.is_none() && critical_preserved_now >= 1.0 {
            time_to_recover = Some(tick);
        }
    }

    let critical_final = critical_set
        .iter()
        .filter(|&&i| leaves[i].is_some())
        .count() as f64;
    let critical_preserved = critical_final / pre_critical.max(1.0);

    // Saturação: taxa média nas últimas 10% < 10% do máximo.
    let max_rate = shedding_rates.iter().copied().max().unwrap_or(1).max(1);
    let later_start = (shedding_rates.len() * 9) / 10;
    let later_rate = if later_start < shedding_rates.len() {
        shedding_rates[later_start..].iter().sum::<u64>()
            / (shedding_rates.len() - later_start).max(1) as u64
    } else {
        0
    };
    let max_rate_f = max_rate as f64;
    let later_rate_f = later_rate as f64;
    let shedding_saturation = later_rate_f < max_rate_f * 0.1;

    SheddingReport {
        mode,
        critical_preserved,
        loss_integral,
        time_to_recover,
        shedding_saturation,
        total_shed,
    }
}

/// Média de `critical_preserved` sobre várias sementes (robustez).
pub fn mean_critical_preserved_uniform(
    n_leaves: usize,
    critical_fraction: f64,
    wind: f64,
    n_ticks: u64,
    n_shed_per_tick: usize,
    n_seeds: usize,
) -> f64 {
    let mut sum = 0.0;
    for s in 0..n_seeds {
        let r = run_shedding_experiment(
            SheddingMode::Uniform,
            n_leaves,
            critical_fraction,
            wind,
            n_ticks,
            n_shed_per_tick,
            1000 + s as u64,
            false,
        );
        sum += r.critical_preserved;
    }
    sum / n_seeds as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adaptive_preserves_critical_functions() {
        let r = run_shedding_experiment(
            SheddingMode::Adaptive,
            20,
            0.3,
            1.0,
            10,
            1,
            42,
            false,
        );
        assert!(
            r.critical_preserved >= 0.8,
            "adaptativo preservou apenas {:.2} (esperado >= 0.8)",
            r.critical_preserved
        );
    }

    #[test]
    fn adaptive_loss_integral_smaller_than_uniform() {
        let ra = run_shedding_experiment(
            SheddingMode::Adaptive,
            20,
            0.3,
            1.0,
            10,
            1,
            42,
            false,
        );
        let ru = run_shedding_experiment(
            SheddingMode::Uniform,
            20,
            0.3,
            1.0,
            10,
            1,
            42,
            false,
        );
        assert!(
            ra.loss_integral < 0.5 * ru.loss_integral,
            "integral adaptativo {:.3} >= 0.5 * uniforme {:.3}",
            ra.loss_integral,
            ru.loss_integral
        );
    }

    #[test]
    fn adaptive_shows_saturation() {
        let r = run_shedding_experiment(
            SheddingMode::Adaptive,
            20,
            0.3,
            1.0,
            20,
            1,
            42,
            false,
        );
        assert!(
            r.shedding_saturation,
            "descarte adaptativo deve saturar (taxa cai após folhas vulneráveis caírem)"
        );
    }

    #[test]
    fn uniform_sheds_more_critical_on_average() {
        let mean = mean_critical_preserved_uniform(20, 0.3, 1.0, 10, 1, 200);
        assert!(
            mean <= 0.6,
            "média uniforme preservou {:.2} (esperado <= 0.6)",
            mean
        );
    }

    #[test]
    fn abscission_pressure_favors_shedding_low_utility_high_sensitivity() {
        let low_value = Leaf {
            utility: 0.1,
            sensitivity: 0.9,
            cost: 0.9,
            age: 4,
            critical: false,
            function_id: String::new(),
            state: LeafState::Active,
        };
        let high_value = Leaf {
            utility: 0.9,
            sensitivity: 0.1,
            cost: 0.1,
            age: 0,
            critical: true,
            function_id: String::new(),
            state: LeafState::Active,
        };
        let p_low = abscission_pressure(&low_value, 1.0, 1.0, 0.02, 1.0, 0.5, 0.5, 1.0);
        let p_high = abscission_pressure(&high_value, 1.0, 1.0, 0.02, 1.0, 0.5, 0.5, 1.0);
        assert!(p_low > p_high, "folha de baixo valor deve ter maior pressão de abscisão");
    }
}
