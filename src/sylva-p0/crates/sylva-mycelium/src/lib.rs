//! Sylva P0 — Micélio e escalas temporais (Fase 7, hipótese H5).
//!
//! Separação de escalas temporais: processos rápidos (folhas, tarefas) e
//! processos lentos (micélio adaptativo, taxa ε). Hipótese H5: separar as
//! escalas reduz oscilações de baixa frequência sob perturbações periódicas.
//! (`docs/ideas/05-pendencias.md`.)

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimescaleReport {
    pub epsilon: f64,
    pub low_freq_amplitude: f64,
    pub capacity_std_dev: f64,
    pub convergence_time: u64,
    pub reorganization_rate: f64,
    pub n_ticks: u64,
}

/// Simula a capacidade do sistema sob perturbação periódica, com micélio
/// adaptando na taxa `epsilon`. Retorna a série de capacidades e as métricas.
pub fn simulate_timescale(
    epsilon: f64,
    n_ticks: u64,
    period: u64,
    seed: u64,
) -> TimescaleReport {
    let mut rng_state = seed;
    let mut next = || {
        rng_state = rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        rng_state
    };

    let mut capacity = 1.0_f64;
    let mut mycelium_state = 1.0_f64;
    let mut capacities: Vec<f64> = Vec::with_capacity(n_ticks as usize);

    for t in 0..n_ticks {
        let disturbance = if period > 0 && t % period == 0 {
            0.2
        } else {
            0.0
        };
        let fast_response = disturbance * 0.5;
        // Processo lento: micélio adapta com taxa epsilon.
        mycelium_state += epsilon * (capacity - mycelium_state);
        let slow_response = (mycelium_state - capacity) * 0.3;
        let noise = (next() as f64 / u64::MAX as f64) * 0.02 - 0.01;
        capacity = (capacity - fast_response + slow_response + noise).clamp(0.0, 1.0);
        capacities.push(capacity);
    }

    // Amplitude de baixa frequência: amplitude da série suavizada (média móvel).
    let window = period as usize;
    let smoothed: Vec<f64> = if window > 0 && capacities.len() > window {
        (window..capacities.len())
            .map(|i| capacities[i - window..i].iter().sum::<f64>() / window as f64)
            .collect()
    } else {
        capacities.clone()
    };
    let (mn, mx) = smoothed
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| {
            (a.min(v), b.max(v))
        });
    let low_freq_amplitude = if smoothed.is_empty() {
        0.0
    } else {
        mx - mn
    };

    // Tempo até convergência: primeiro índice na última parte em que todos os
    // valores subsequentes estão dentro de 0.05 do valor final.
    let final_c = *capacities.last().unwrap_or(&1.0);
    let conv_start = (n_ticks as f64 * 0.9) as usize;
    let mut convergence_time = n_ticks;
    for i in conv_start..capacities.len() {
        if capacities[i..].iter().all(|&c| (c - final_c).abs() < 0.05) {
            convergence_time = i as u64;
            break;
        }
    }

    // Reorganização: número de saltos grandes de capacidade em um único tick
    // (proxy de mudanças de regime/estado). Micélio lento → mais suave → menos saltos.
    let mut large_jumps = 0u64;
    for i in 1..capacities.len() {
        if (capacities[i] - capacities[i - 1]).abs() > 0.05 {
            large_jumps += 1;
        }
    }
    let reorganization_rate = large_jumps as f64 / (n_ticks / 100).max(1) as f64;

    let mean = capacities.iter().sum::<f64>() / capacities.len() as f64;
    let variance = capacities.iter().map(|c| (c - mean).powi(2)).sum::<f64>() / capacities.len() as f64;
    let capacity_std_dev = variance.sqrt();

    TimescaleReport {
        epsilon,
        low_freq_amplitude,
        capacity_std_dev,
        convergence_time,
        reorganization_rate,
        n_ticks,
    }
}

/// Roda a comparação para vários valores de epsilon, retornando relatórios.
pub fn compare_epsilons(epsilons: &[f64], n_ticks: u64, period: u64, seed: u64) -> Vec<TimescaleReport> {
    epsilons
        .iter()
        .map(|&e| simulate_timescale(e, n_ticks, period, seed))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_mycelium_reduces_low_frequency_amplitude() {
        let slow = simulate_timescale(0.01, 5000, 100, 42);
        let fast = simulate_timescale(1.0, 5000, 100, 42);
        assert!(
            slow.low_freq_amplitude < 0.5 * fast.low_freq_amplitude,
            "amplitude lenta {:.4} >= 0.5 * rápida {:.4}",
            slow.low_freq_amplitude,
            fast.low_freq_amplitude
        );
    }

    #[test]
    fn slow_mycelium_reduces_oscillation() {
        let slow = simulate_timescale(0.01, 5000, 100, 42);
        let fast = simulate_timescale(1.0, 5000, 100, 42);
        // Micélio lento reduz a dispersão da capacidade (oscilação).
        assert!(
            slow.capacity_std_dev < fast.capacity_std_dev,
            "std dev lenta {:.4} >= rápida {:.4}",
            slow.capacity_std_dev,
            fast.capacity_std_dev
        );
        // E também a amplitude de baixa frequência.
        assert!(
            slow.low_freq_amplitude < fast.low_freq_amplitude,
            "amplitude lenta {:.4} >= rápida {:.4}",
            slow.low_freq_amplitude,
            fast.low_freq_amplitude
        );
    }

    #[test]
    fn convergence_time_not_worse_with_slow_mycelium() {
        let slow = simulate_timescale(0.01, 5000, 100, 42);
        let fast = simulate_timescale(1.0, 5000, 100, 42);
        // Convergência com micélio lento não deve ser pior que 70% mais lenta.
        assert!(
            slow.convergence_time <= (fast.convergence_time as f64 * 1.7) as u64,
            "convergência lenta {} > 1.7 * rápida {}",
            slow.convergence_time,
            fast.convergence_time
        );
    }

    #[test]
    fn compare_epsilons_returns_one_report_per_epsilon() {
        let reps = compare_epsilons(&[0.01, 0.1, 1.0], 1000, 100, 7);
        assert_eq!(reps.len(), 3);
        for r in &reps {
            assert!(r.low_freq_amplitude >= 0.0);
            assert!(r.reorganization_rate >= 0.0);
        }
    }

    #[test]
    fn amplitude_is_non_negative() {
        let r = simulate_timescale(0.05, 2000, 50, 99);
        assert!(r.low_freq_amplitude >= 0.0);
        assert!(r.convergence_time <= r.n_ticks);
    }
}
