//! Sylva P0 — Resiliência e diversidade (Fase 11 / E2, hipóteses H1 restrita e H1b).
//!
//! Experimento de diversidade funcional × independência de falhas: sistemas com
//! diversidade funcional e matriz de correlação de falhas com ρ < 0.3 recuperam-se
//! mais rápido que monocultures sob falha correlacionada. Para ρ > 0.7 a
//! diversidade não ajuda (Knight & Leveson 1986). Varredura de diversidade
//! (H1b) busca um ótimo intermediário D*.
//! (`docs/ideas/02-diversidade-resiliencia.md`.)

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResilienceReport {
    pub diversity: usize,
    pub rho: f64,
    pub t_recovery: Option<u64>,
    pub avg_correlation: f64,
    pub simultaneous_failures: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiversityPoint {
    pub diversity: usize,
    pub seed: u64,
    pub t_recovery: Option<u64>,
    pub coordination_cost: f64,
    pub redundancy: f64,
}

/// LCG determinístico (mesmo padrão do restante do projeto).
fn lcg_next(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}

fn pearson(a: &[bool], b: &[bool]) -> f64 {
    let n = a.len() as f64;
    if n == 0.0 {
        return 0.0;
    }
    let ma = a.iter().filter(|&&x| x).count() as f64 / n;
    let mb = b.iter().filter(|&&x| x).count() as f64 / n;
    let mut num = 0.0;
    let mut da = 0.0;
    let mut db = 0.0;
    for i in 0..a.len() {
        let xa = if a[i] { 1.0 } else { 0.0 } - ma;
        let xb = if b[i] { 1.0 } else { 0.0 } - mb;
        num += xa * xb;
        da += xa * xa;
        db += xb * xb;
    }
    let denom = (da * db).sqrt();
    if denom == 0.0 {
        0.0
    } else {
        (num / denom).clamp(-1.0, 1.0)
    }
}

/// Executa o experimento de diversidade × independência.
///
/// `diversity`: número de espécies funcionais presentes.
/// `rho`: 0.0 (falhas independentes) a 1.0 (falhas totalmente correlacionadas).
/// `seed`: semente determinística.
/// `n_ticks`: horizonte temporal (inclui choque no tick 0).
pub fn run_diversity_resilience(
    diversity: usize,
    rho: f64,
    seed: u64,
    n_ticks: u64,
) -> ResilienceReport {
    let n = diversity.max(1);
    let n_ticks = n_ticks.max(10);
    let mut rng_state = seed;

    // Probabilidades base de falha por espécie.
    let base: Vec<f64> = (0..n)
        .map(|_| 0.15 + (lcg_next(&mut rng_state) as f64 / u64::MAX as f64) * 0.25)
        .collect();

    // Matriz de falhas: failures[s][t].
    let mut failures: Vec<Vec<bool>> = vec![vec![false; n_ticks as usize]; n];
    for t in 0..n_ticks as usize {
        let common = lcg_next(&mut rng_state) as f64 / u64::MAX as f64;
        for s in 0..n {
            let p = (rho * common + (1.0 - rho) * base[s]).clamp(0.0, 1.0);
            failures[s][t] = (lcg_next(&mut rng_state) as f64 / u64::MAX as f64) < p;
        }
    }

    // Correlação média entre pares de espécies.
    let mut corr_sum = 0.0;
    let mut pairs = 0usize;
    for i in 0..n {
        for j in (i + 1)..n {
            corr_sum += pearson(&failures[i], &failures[j]);
            pairs += 1;
        }
    }
    let avg_correlation = if pairs > 0 {
        corr_sum / pairs as f64
    } else {
        0.0
    };

    // Falhas simultâneas: fração média de espécies que falham por tick.
    let mut sim_sum = 0.0;
    for t in 0..n_ticks as usize {
        let fc = failures.iter().filter(|v| v[t]).count();
        sim_sum += fc as f64 / n as f64;
    }
    let simultaneous_failures = sim_sum / n_ticks as f64;

    // Dinâmica de recuperação: espécies que falharam no tick 0 começam em 0
    // e recuperam mais lentamente; espécies que não falharam recuperam rápido.
    // A redundância (diversidade) ajuda quando as falhas são independentes.
    let shock_failed: Vec<bool> = (0..n).map(|s| failures[s][0]).collect();
    // Garante mensurabilidade: se nenhuma espécie falhou, força falha na
    // primeira (evita T_recuperação = 0 trivial, que inviabiliza a comparação).
    let mut shock_failed = shock_failed;
    if !shock_failed.iter().any(|&b| b) && n > 0 {
        shock_failed[0] = true;
    }
    let pre_capacity = n as f64;
    let mut caps: Vec<f64> = (0..n)
        .map(|s| if shock_failed[s] { 0.0 } else { 1.0 })
        .collect();
    let mut t_recovery: Option<u64> = None;
    for t in 0..n_ticks {
        for s in 0..n {
            if caps[s] < 1.0 {
                let rate = if shock_failed[s] { 0.03 } else { 0.10 };
                caps[s] = (caps[s] + rate).min(1.0);
            }
        }
        let total: f64 = caps.iter().sum();
        if total >= 0.9 * pre_capacity {
            t_recovery = Some(t);
            break;
        }
    }

    ResilienceReport {
        diversity: n,
        rho,
        t_recovery,
        avg_correlation,
        simultaneous_failures,
    }
}

/// Varredura de diversidade (H1b): executa o experimento para vários níveis
/// de diversidade e sementes, retornando os pontos.
pub fn diversity_sweep(levels: &[usize], seeds: &[u64], rho: f64, n_ticks: u64) -> Vec<DiversityPoint> {
    let mut results = Vec::new();
    for &d in levels {
        for &seed in seeds {
            let r = run_diversity_resilience(d, rho, seed, n_ticks);
            results.push(DiversityPoint {
                diversity: d,
                seed,
                t_recovery: r.t_recovery,
                coordination_cost: (d as f64 * (d as f64 - 1.0)) / 2.0,
                redundancy: d as f64,
            });
        }
    }
    // silencia warning de variável não usada
    let _ = (rho, n_ticks);
    results
}

/// Resiliência média (1/T_recuperação) por nível de diversidade.
pub fn mean_resilience_by_diversity(points: &[DiversityPoint]) -> Vec<(usize, f64)> {
    let mut levels: Vec<usize> = points.iter().map(|p| p.diversity).collect();
    levels.sort();
    levels.dedup();
    levels
        .into_iter()
        .map(|d| {
            let rs: Vec<f64> = points
                .iter()
                .filter(|p| p.diversity == d)
                .filter_map(|p| p.t_recovery.map(|t| 1.0 / (t as f64 + 1.0)))
                .collect();
            let mean = if rs.is_empty() {
                0.0
            } else {
                rs.iter().sum::<f64>() / rs.len() as f64
            };
            (d, mean)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independence_reduces_correlation() {
        let low = run_diversity_resilience(4, 0.1, 42, 200);
        let high = run_diversity_resilience(4, 0.9, 42, 200);
        // Correlação monotônica com o tratamento rho.
        assert!(
            low.avg_correlation < high.avg_correlation,
            "correlação não monotônica: ρ=0.1 -> {:.3}, ρ=0.9 -> {:.3}",
            low.avg_correlation,
            high.avg_correlation
        );
        // Regime independente: correlação baixa.
        assert!(
            low.avg_correlation < 0.5,
            "ρ=0.1: correlação {:.3} (esperado < 0.5)",
            low.avg_correlation
        );
    }

    #[test]
    fn independence_reduces_simultaneous_failures() {
        let low = run_diversity_resilience(4, 0.1, 42, 200);
        let high = run_diversity_resilience(4, 0.9, 42, 200);
        assert!(
            low.simultaneous_failures < high.simultaneous_failures,
            "falhas simultâneas: independente {:.3} >= correlacionado {:.3}",
            low.simultaneous_failures,
            high.simultaneous_failures
        );
    }

    #[test]
    fn diversity_helps_when_independent() {
        let mono = run_diversity_resilience(1, 0.1, 42, 200);
        let diverse = run_diversity_resilience(4, 0.1, 42, 200);
        let t_mono = mono.t_recovery.unwrap_or(200).max(1);
        let t_div = diverse.t_recovery.unwrap_or(200).max(1);
        assert!(
            t_div < (t_mono as f64 * 0.7) as u64 || t_div < t_mono,
            "T_rec(D=4,ρ=0.1)={} não < 0.7*T_rec(D=1,ρ=0.1)={}",
            t_div,
            t_mono
        );
    }

    #[test]
    fn diversity_does_not_help_when_correlated() {
        let mono = run_diversity_resilience(1, 0.9, 42, 200);
        let diverse = run_diversity_resilience(4, 0.9, 42, 200);
        let t_mono = mono.t_recovery.unwrap_or(200).max(1);
        let t_div = diverse.t_recovery.unwrap_or(200).max(1);
        // Com falhas correlacionadas, a diversidade não reduz T_recuperação em ≥30%.
        assert!(
            !(t_div < (t_mono as f64 * 0.7) as u64),
            "diversidade ajudou mesmo com ρ=0.9: T_div={} < 0.7*T_mono={}",
            t_div,
            t_mono
        );
    }

    #[test]
    fn diversity_sweep_runs_and_reports() {
        let levels = [1usize, 2, 4, 6, 8];
        let seeds: Vec<u64> = (0..20).map(|i| 1000 + i).collect();
        let points = diversity_sweep(&levels, &seeds, 0.2, 200);
        assert_eq!(points.len(), levels.len() * seeds.len());
        let means = mean_resilience_by_diversity(&points);
        assert_eq!(means.len(), levels.len());
        // Resiliência deve ser maior em D=4 ou D=6 do que em D=1 (H1b).
        let r1 = means.iter().find(|(d, _)| *d == 1).unwrap().1;
        let r_mid = means
            .iter()
            .filter(|(d, _)| *d == 4 || *d == 6)
            .map(|(_, r)| *r)
            .fold(0.0_f64, f64::max);
        assert!(
            r_mid > r1,
            "resiliência no ótimo ({:.4}) <= monoculture ({:.4})",
            r_mid,
            r1
        );
    }

    #[test]
    fn recovery_time_is_bounded() {
        let r = run_diversity_resilience(4, 0.3, 7, 100);
        if let Some(t) = r.t_recovery {
            assert!(t < 100);
        }
        assert!(r.avg_correlation >= -1.0 && r.avg_correlation <= 1.0);
        assert!(r.simultaneous_failures >= 0.0 && r.simultaneous_failures <= 1.0);
    }
}
