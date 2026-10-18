//! Sylva P0 — Tolerâncias de Espécies
//!
//! Perfis de tolerância ambiental de cada espécie, segundo a «lei» da
//! tolerância de Shelford (Odum, *Fundamentos de Ecologia*, cap. 5, pp.
//! 169–170): cada fator tem um **mínimo**, um **máximo** e uma **zona ótima**;
//! tanto a deficiência quanto o excesso causam stress.
//!
//! Item `P0.Od.5` do backlog: adiciona a zona ótima às tolerâncias e corrige a
//! assimetria anterior (o excesso de compute/memória não era penalizado).

use serde::{Deserialize, Serialize};
use sylva_domain::MicroRatio;

/// Faixa de tolerância de um fator ambiental (lei da tolerância de Shelford).
///
/// `min`/`max` são os limites absolutos — fora deles o organismo não
/// persiste. `[opt_min, opt_max]` é a zona ótima, onde o stress é zero.
/// Invariante: `min <= opt_min <= opt_max <= max`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToleranceBand {
    pub min: u64,
    pub opt_min: u64,
    pub opt_max: u64,
    pub max: u64,
}

impl ToleranceBand {
    /// Cria uma faixa. Em compilações de depuração, panica se a invariante
    /// `min <= opt_min <= opt_max <= max` for violada.
    pub fn new(min: u64, opt_min: u64, opt_max: u64, max: u64) -> Self {
        let band = Self {
            min,
            opt_min,
            opt_max,
            max,
        };
        debug_assert!(band.is_valid(), "faixa de tolerância inválida: {band:?}");
        band
    }

    /// Verdadeiro se a invariante da faixa é respeitada.
    pub fn is_valid(&self) -> bool {
        self.min <= self.opt_min && self.opt_min <= self.opt_max && self.opt_max <= self.max
    }

    /// Verdadeiro se o valor está dentro dos limites absolutos.
    pub fn is_within(&self, value: u64) -> bool {
        value >= self.min && value <= self.max
    }

    /// Verdadeiro se o valor está na zona ótima.
    pub fn is_optimal(&self, value: u64) -> bool {
        value >= self.opt_min && value <= self.opt_max
    }

    /// Stress em `[0, 1]`: 0 dentro da zona ótima, crescendo linearmente até 1
    /// nos limites absolutos. Deficiência e excesso são simétricos.
    pub fn stress(&self, value: u64) -> f64 {
        if self.is_optimal(value) {
            return 0.0;
        }
        let (distance, width) = if value < self.opt_min {
            (
                self.opt_min.saturating_sub(value),
                self.opt_min.saturating_sub(self.min).max(1),
            )
        } else {
            (
                value.saturating_sub(self.opt_max),
                self.max.saturating_sub(self.opt_max).max(1),
            )
        };
        (distance as f64 / width as f64).clamp(0.0, 1.0)
    }
}

/// Perfil de tolerância ambiental de uma espécie.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToleranceProfile {
    pub species_type: sylva_domain::SpeciesType,
    pub energy: ToleranceBand,
    pub compute: ToleranceBand,
    pub memory: ToleranceBand,
    pub preferred_soil: Vec<String>,
    pub stress_threshold: MicroRatio,
    pub dormant_threshold: MicroRatio,
}

impl ToleranceProfile {
    /// Verifica se as condições estão dentro dos limites absolutos.
    pub fn is_within_tolerance(&self, energy: u64, compute: u64, memory: u64) -> bool {
        self.energy.is_within(energy)
            && self.compute.is_within(compute)
            && self.memory.is_within(memory)
    }

    /// Stress médio entre os fatores (0.0 = sem stress, 1.0 = stress máximo).
    pub fn stress_level(&self, energy: u64, compute: u64, memory: u64) -> f64 {
        (self.energy.stress(energy)
            + self.compute.stress(compute)
            + self.memory.stress(memory))
            / 3.0
    }

    /// Fração dos fatores atualmente na zona ótima (`[0, 1]`).
    pub fn optimal_ratio(&self, energy: u64, compute: u64, memory: u64) -> f64 {
        let optimal = [
            self.energy.is_optimal(energy),
            self.compute.is_optimal(compute),
            self.memory.is_optimal(memory),
        ]
        .iter()
        .filter(|&&is_optimal| is_optimal)
        .count() as f64;
        optimal / 3.0
    }
}

/// Perfis de tolerância padrão para cada espécie.
pub fn default_tolerances() -> Vec<ToleranceProfile> {
    use sylva_domain::SpeciesType::*;
    vec![
        ToleranceProfile {
            species_type: Producer,
            energy: ToleranceBand::new(50, 500, 2_500, 5_000),
            compute: ToleranceBand::new(10_000, 40_000, 200_000, 500_000),
            memory: ToleranceBand::new(10_000, 40_000, 200_000, 500_000),
            preferred_soil: vec!["SHALLOW".into(), "INTERMEDIATE".into()],
            stress_threshold: MicroRatio::new(300_000).unwrap(),
            dormant_threshold: MicroRatio::new(100_000).unwrap(),
        },
        ToleranceProfile {
            species_type: Consumer,
            energy: ToleranceBand::new(200, 1_000, 5_000, 10_000),
            compute: ToleranceBand::new(100_000, 250_000, 600_000, 1_000_000),
            memory: ToleranceBand::new(100_000, 250_000, 600_000, 1_000_000),
            preferred_soil: vec!["RICH".into(), "INTERMEDIATE".into()],
            stress_threshold: MicroRatio::new(400_000).unwrap(),
            dormant_threshold: MicroRatio::new(150_000).unwrap(),
        },
        ToleranceProfile {
            species_type: Decomposer,
            energy: ToleranceBand::new(30, 300, 1_500, 3_000),
            compute: ToleranceBand::new(5_000, 20_000, 100_000, 200_000),
            memory: ToleranceBand::new(50_000, 100_000, 300_000, 500_000),
            preferred_soil: vec!["INTERMEDIATE".into(), "SHALLOW".into()],
            stress_threshold: MicroRatio::new(250_000).unwrap(),
            dormant_threshold: MicroRatio::new(80_000).unwrap(),
        },
        ToleranceProfile {
            species_type: Mutualist,
            energy: ToleranceBand::new(80, 500, 2_500, 5_000),
            compute: ToleranceBand::new(20_000, 60_000, 250_000, 500_000),
            memory: ToleranceBand::new(50_000, 100_000, 300_000, 500_000),
            preferred_soil: vec!["INTERMEDIATE".into()],
            stress_threshold: MicroRatio::new(350_000).unwrap(),
            dormant_threshold: MicroRatio::new(120_000).unwrap(),
        },
        ToleranceProfile {
            species_type: Defender,
            energy: ToleranceBand::new(100, 1_000, 4_000, 8_000),
            compute: ToleranceBand::new(50_000, 150_000, 500_000, 800_000),
            memory: ToleranceBand::new(50_000, 150_000, 500_000, 800_000),
            preferred_soil: vec!["RICH".into(), "INTERMEDIATE".into()],
            stress_threshold: MicroRatio::new(450_000).unwrap(),
            dormant_threshold: MicroRatio::new(200_000).unwrap(),
        },
        ToleranceProfile {
            species_type: Pioneer,
            energy: ToleranceBand::new(20, 200, 1_000, 2_000),
            compute: ToleranceBand::new(5_000, 10_000, 60_000, 100_000),
            memory: ToleranceBand::new(5_000, 10_000, 60_000, 100_000),
            preferred_soil: vec!["SHALLOW".into(), "DEGRADED".into()],
            stress_threshold: MicroRatio::new(200_000).unwrap(),
            dormant_threshold: MicroRatio::new(50_000).unwrap(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn producer_tolerates_low_resources() {
        let tolerances = default_tolerances();
        let producer = tolerances
            .iter()
            .find(|t| t.species_type == sylva_domain::SpeciesType::Producer)
            .unwrap();
        assert!(producer.is_within_tolerance(100, 20_000, 20_000));
        assert!(!producer.is_within_tolerance(10, 20_000, 20_000));
    }

    #[test]
    fn consumer_needs_more_resources() {
        let tolerances = default_tolerances();
        let consumer = tolerances
            .iter()
            .find(|t| t.species_type == sylva_domain::SpeciesType::Consumer)
            .unwrap();
        assert!(consumer.is_within_tolerance(500, 200_000, 200_000));
        assert!(!consumer.is_within_tolerance(50, 200_000, 200_000));
    }

    #[test]
    fn pioneer_survives_harsh_conditions() {
        let tolerances = default_tolerances();
        let pioneer = tolerances
            .iter()
            .find(|t| t.species_type == sylva_domain::SpeciesType::Pioneer)
            .unwrap();
        assert!(pioneer.is_within_tolerance(30, 10_000, 10_000));
    }

    #[test]
    fn stress_level_increases_with_deprivation() {
        let tolerances = default_tolerances();
        let consumer = tolerances
            .iter()
            .find(|t| t.species_type == sylva_domain::SpeciesType::Consumer)
            .unwrap();
        let low_stress = consumer.stress_level(500, 200_000, 200_000);
        let high_stress = consumer.stress_level(10, 10_000, 10_000);
        assert!(high_stress > low_stress);
    }

    #[test]
    fn default_profiles_have_ordered_bands() {
        for profile in default_tolerances() {
            for band in [&profile.energy, &profile.compute, &profile.memory] {
                assert!(band.is_valid(), "faixa inválida: {band:?}");
            }
        }
    }

    #[test]
    fn stress_is_zero_inside_the_optimum_zone() {
        let band = ToleranceBand::new(100, 200, 300, 400);
        assert_eq!(band.stress(200), 0.0);
        assert_eq!(band.stress(250), 0.0);
        assert_eq!(band.stress(300), 0.0);
        assert!(band.is_optimal(250));
        assert!(!band.is_optimal(150));
    }

    #[test]
    fn stress_is_symmetric_between_deficiency_and_excess() {
        // Distância igual à zona ótima, em lados opostos, deve dar o mesmo stress.
        let band = ToleranceBand::new(100, 200, 300, 400);
        assert_eq!(band.stress(150), band.stress(350));
        // A meio caminho da zona ótima até o limite.
        assert_eq!(band.stress(150), 0.5);
    }

    #[test]
    fn stress_reaches_one_at_the_absolute_limits() {
        let band = ToleranceBand::new(100, 200, 300, 400);
        assert_eq!(band.stress(100), 1.0);
        assert_eq!(band.stress(400), 1.0);
        // Fora dos limites, permanece no máximo.
        assert_eq!(band.stress(500), 1.0);
        assert!(!band.is_within(500));
    }

    #[test]
    fn excess_of_compute_and_memory_is_penalized() {
        // Regressão da assimetria corrigida: excesso em compute e memória
        // agora também gera stress (antes só energia era penalizada).
        let tolerances = default_tolerances();
        let consumer = tolerances
            .iter()
            .find(|t| t.species_type == sylva_domain::SpeciesType::Consumer)
            .unwrap();
        let within_optimum = consumer.stress_level(3_000, 400_000, 400_000);
        let compute_excess = consumer.stress_level(3_000, 950_000, 400_000);
        let memory_excess = consumer.stress_level(3_000, 400_000, 950_000);
        assert_eq!(within_optimum, 0.0);
        assert!(compute_excess > 0.0, "excesso de compute deve gerar stress");
        assert!(memory_excess > 0.0, "excesso de memória deve gerar stress");
    }

    #[test]
    fn optimal_ratio_counts_optimal_factors() {
        let tolerances = default_tolerances();
        let consumer = tolerances
            .iter()
            .find(|t| t.species_type == sylva_domain::SpeciesType::Consumer)
            .unwrap();
        assert_eq!(consumer.optimal_ratio(3_000, 400_000, 400_000), 1.0);
        // Energia abaixo da zona ótima, compute e memória nela.
        assert_eq!(consumer.optimal_ratio(300, 400_000, 400_000), 2.0 / 3.0);
        assert_eq!(consumer.optimal_ratio(300, 50_000, 400_000), 1.0 / 3.0);
    }
}
