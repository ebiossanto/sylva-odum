//! Sylva P0 â€” MicÃ©lio e escalas temporais (Fase 7, hipÃ³tese H5).
//!
//! SeparaÃ§Ã£o de escalas temporais: processos rÃ¡pidos (folhas, tarefas) e
//! processos lentos (micÃ©lio adaptativo, taxa Îµ). HipÃ³tese H5: separar as
//! escalas reduz oscilaÃ§Ãµes de baixa frequÃªncia sob perturbaÃ§Ãµes periÃ³dicas.
//! (`docs/ideas/05-pendencias.md`.)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimescaleReport {
    pub epsilon: f64,
    pub low_freq_amplitude: f64,
    pub capacity_std_dev: f64,
    pub convergence_time: u64,
    pub reorganization_rate: f64,
    pub n_ticks: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceSummary {
    pub region_id: String,
    pub total_energy: u64,
    pub total_compute: u64,
    pub total_memory: u64,
    pub ecoid_count: u64,
    pub digest: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MyceliumNode {
    pub region_id: String,
    pub summary: ResourceSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MyceliumNetwork {
    pub nodes: HashMap<String, MyceliumNode>,
}

impl MyceliumNetwork {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
        }
    }

    pub fn register(&mut self, node: MyceliumNode) {
        self.nodes.insert(node.region_id.clone(), node);
    }

    pub fn get(&self, region_id: &str) -> Option<&MyceliumNode> {
        self.nodes.get(region_id)
    }

    /// Chaves de resumo que diferem entre dois nÃ³s (anti-entropia diferencial).
    pub fn diff(&self, a: &str, b: &str) -> Vec<String> {
        let (Some(na), Some(nb)) = (self.nodes.get(a), self.nodes.get(b)) else {
            return vec![];
        };
        let mut diffs = Vec::new();
        if na.summary.total_energy != nb.summary.total_energy {
            diffs.push("energy".to_string());
        }
        if na.summary.total_compute != nb.summary.total_compute {
            diffs.push("compute".to_string());
        }
        if na.summary.total_memory != nb.summary.total_memory {
            diffs.push("memory".to_string());
        }
        if na.summary.ecoid_count != nb.summary.ecoid_count {
            diffs.push("ecoid_count".to_string());
        }
        if na.summary.digest != nb.summary.digest {
            diffs.push("digest".to_string());
        }
        diffs
    }

    /// ReconciliaÃ§Ã£o: copia o resumo de `source` para `target`. Retorna true se aplicado.
    pub fn reconcile(&mut self, target: &str, source: &str) -> bool {
        if let Some(src) = self.nodes.get(source).cloned() {
            if let Some(tgt) = self.nodes.get_mut(target) {
                tgt.summary = src.summary;
                return true;
            }
        }
        false
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

#[cfg(test)]
mod network_tests {
    use super::*;

    fn make_node(region: &str, energy: u64, digest: u64) -> MyceliumNode {
        MyceliumNode {
            region_id: region.to_string(),
            summary: ResourceSummary {
                region_id: region.to_string(),
                total_energy: energy,
                total_compute: 100,
                total_memory: 200,
                ecoid_count: 5,
                digest,
            },
        }
    }

    #[test]
    fn register_and_get() {
        let mut net = MyceliumNetwork::new();
        net.register(make_node("r1", 10, 1));
        assert_eq!(net.node_count(), 1);
        assert!(net.get("r1").is_some());
        assert!(net.get("r2").is_none());
    }

    #[test]
    fn diff_detects_differences() {
        let mut net = MyceliumNetwork::new();
        net.register(make_node("r1", 10, 1));
        net.register(make_node("r2", 20, 1));
        let diffs = net.diff("r1", "r2");
        assert!(diffs.contains(&"energy".to_string()));
        assert!(!diffs.contains(&"digest".to_string()));
    }

    #[test]
    fn diff_empty_when_identical() {
        let mut net = MyceliumNetwork::new();
        net.register(make_node("r1", 10, 1));
        net.register(make_node("r2", 10, 1));
        assert!(net.diff("r1", "r2").is_empty());
    }

    #[test]
    fn reconcile_copies_summary() {
        let mut net = MyceliumNetwork::new();
        net.register(make_node("r1", 10, 1));
        net.register(make_node("r2", 20, 2));
        assert!(net.reconcile("r1", "r2"));
        assert_eq!(net.get("r1").unwrap().summary.total_energy, 20);
        assert_eq!(net.get("r1").unwrap().summary.digest, 2);
    }

    #[test]
    fn reconcile_fails_for_missing_node() {
        let mut net = MyceliumNetwork::new();
        net.register(make_node("r1", 10, 1));
        assert!(!net.reconcile("r1", "r2"));
        assert!(!net.reconcile("r3", "r1"));
    }
}

/// Simula a capacidade do sistema sob perturbaÃ§Ã£o periÃ³dica, com micÃ©lio
/// adaptando na taxa `epsilon`. Retorna a sÃ©rie de capacidades e as mÃ©tricas.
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
        // Processo lento: micÃ©lio adapta com taxa epsilon.
        mycelium_state += epsilon * (capacity - mycelium_state);
        let slow_response = (mycelium_state - capacity) * 0.3;
        let noise = (next() as f64 / u64::MAX as f64) * 0.02 - 0.01;
        capacity = (capacity - fast_response + slow_response + noise).clamp(0.0, 1.0);
        capacities.push(capacity);
    }

    // Amplitude de baixa frequÃªncia: amplitude da sÃ©rie suavizada (mÃ©dia mÃ³vel).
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

    // Tempo atÃ© convergÃªncia: primeiro Ã­ndice na Ãºltima parte em que todos os
    // valores subsequentes estÃ£o dentro de 0.05 do valor final.
    let final_c = *capacities.last().unwrap_or(&1.0);
    let conv_start = (n_ticks as f64 * 0.9) as usize;
    let mut convergence_time = n_ticks;
    for i in conv_start..capacities.len() {
        if capacities[i..].iter().all(|&c| (c - final_c).abs() < 0.05) {
            convergence_time = i as u64;
            break;
        }
    }

    // ReorganizaÃ§Ã£o: nÃºmero de saltos grandes de capacidade em um Ãºnico tick
    // (proxy de mudanÃ§as de regime/estado). MicÃ©lio lento â†’ mais suave â†’ menos saltos.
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

/// Roda a comparaÃ§Ã£o para vÃ¡rios valores de epsilon, retornando relatÃ³rios.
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
            "amplitude lenta {:.4} >= 0.5 * rÃ¡pida {:.4}",
            slow.low_freq_amplitude,
            fast.low_freq_amplitude
        );
    }

    #[test]
    fn slow_mycelium_reduces_oscillation() {
        let slow = simulate_timescale(0.01, 5000, 100, 42);
        let fast = simulate_timescale(1.0, 5000, 100, 42);
        // MicÃ©lio lento reduz a dispersÃ£o da capacidade (oscilaÃ§Ã£o).
        assert!(
            slow.capacity_std_dev < fast.capacity_std_dev,
            "std dev lenta {:.4} >= rÃ¡pida {:.4}",
            slow.capacity_std_dev,
            fast.capacity_std_dev
        );
        // E tambÃ©m a amplitude de baixa frequÃªncia.
        assert!(
            slow.low_freq_amplitude < fast.low_freq_amplitude,
            "amplitude lenta {:.4} >= rÃ¡pida {:.4}",
            slow.low_freq_amplitude,
            fast.low_freq_amplitude
        );
    }

    #[test]
    fn convergence_time_not_worse_with_slow_mycelium() {
        let slow = simulate_timescale(0.01, 5000, 100, 42);
        let fast = simulate_timescale(1.0, 5000, 100, 42);
        // ConvergÃªncia com micÃ©lio lento nÃ£o deve ser pior que 70% mais lenta.
        assert!(
            slow.convergence_time <= (fast.convergence_time as f64 * 1.7) as u64,
            "convergÃªncia lenta {} > 1.7 * rÃ¡pida {}",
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
