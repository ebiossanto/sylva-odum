//! Sylva P0 — Species Tolerances
//!
//! Environmental tolerance profiles for each species.

use serde::{Deserialize, Serialize};
use sylva_domain::MicroRatio;

/// Environmental tolerance range for a species.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToleranceProfile {
    pub species_type: sylva_domain::SpeciesType,
    pub min_energy: u64,
    pub max_energy: u64,
    pub min_compute: u64,
    pub max_compute: u64,
    pub min_memory: u64,
    pub max_memory: u64,
    pub preferred_soil: Vec<String>,
    pub stress_threshold: MicroRatio,
    pub dormant_threshold: MicroRatio,
}

impl ToleranceProfile {
    /// Check if conditions are within tolerance.
    pub fn is_within_tolerance(&self, energy: u64, compute: u64, memory: u64) -> bool {
        energy >= self.min_energy
            && energy <= self.max_energy
            && compute >= self.min_compute
            && compute <= self.max_compute
            && memory >= self.min_memory
            && memory <= self.max_memory
    }

    /// Calculate stress level (0.0 = no stress, 1.0 = max stress).
    pub fn stress_level(&self, energy: u64, compute: u64, memory: u64) -> f64 {
        let energy_stress = if energy < self.min_energy {
            1.0
        } else if energy > self.max_energy {
            (energy - self.max_energy) as f64 / self.max_energy as f64
        } else {
            0.0
        };
        let compute_stress = if compute < self.min_compute {
            1.0
        } else {
            0.0
        };
        let memory_stress = if memory < self.min_memory {
            1.0
        } else {
            0.0
        };
        (energy_stress + compute_stress + memory_stress) / 3.0
    }
}

/// Default tolerance profiles for each species.
pub fn default_tolerances() -> Vec<ToleranceProfile> {
    use sylva_domain::SpeciesType::*;
    vec![
        ToleranceProfile {
            species_type: Producer,
            min_energy: 50,
            max_energy: 5000,
            min_compute: 10_000,
            max_compute: 500_000,
            min_memory: 10_000,
            max_memory: 500_000,
            preferred_soil: vec!["SHALLOW".into(), "INTERMEDIATE".into()],
            stress_threshold: MicroRatio::new(300_000).unwrap(),
            dormant_threshold: MicroRatio::new(100_000).unwrap(),
        },
        ToleranceProfile {
            species_type: Consumer,
            min_energy: 200,
            max_energy: 10_000,
            min_compute: 100_000,
            max_compute: 1_000_000,
            min_memory: 100_000,
            max_memory: 1_000_000,
            preferred_soil: vec!["RICH".into(), "INTERMEDIATE".into()],
            stress_threshold: MicroRatio::new(400_000).unwrap(),
            dormant_threshold: MicroRatio::new(150_000).unwrap(),
        },
        ToleranceProfile {
            species_type: Decomposer,
            min_energy: 30,
            max_energy: 3000,
            min_compute: 5_000,
            max_compute: 200_000,
            min_memory: 50_000,
            max_memory: 500_000,
            preferred_soil: vec!["INTERMEDIATE".into(), "SHALLOW".into()],
            stress_threshold: MicroRatio::new(250_000).unwrap(),
            dormant_threshold: MicroRatio::new(80_000).unwrap(),
        },
        ToleranceProfile {
            species_type: Mutualist,
            min_energy: 80,
            max_energy: 5000,
            min_compute: 20_000,
            max_compute: 500_000,
            min_memory: 50_000,
            max_memory: 500_000,
            preferred_soil: vec!["INTERMEDIATE".into()],
            stress_threshold: MicroRatio::new(350_000).unwrap(),
            dormant_threshold: MicroRatio::new(120_000).unwrap(),
        },
        ToleranceProfile {
            species_type: Defender,
            min_energy: 100,
            max_energy: 8000,
            min_compute: 50_000,
            max_compute: 800_000,
            min_memory: 50_000,
            max_memory: 800_000,
            preferred_soil: vec!["RICH".into(), "INTERMEDIATE".into()],
            stress_threshold: MicroRatio::new(450_000).unwrap(),
            dormant_threshold: MicroRatio::new(200_000).unwrap(),
        },
        ToleranceProfile {
            species_type: Pioneer,
            min_energy: 20,
            max_energy: 2000,
            min_compute: 5_000,
            max_compute: 100_000,
            min_memory: 5_000,
            max_memory: 100_000,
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
        let producer = tolerances.iter().find(|t| t.species_type == sylva_domain::SpeciesType::Producer).unwrap();
        assert!(producer.is_within_tolerance(100, 20_000, 20_000));
        assert!(!producer.is_within_tolerance(10, 20_000, 20_000));
    }

    #[test]
    fn consumer_needs_more_resources() {
        let tolerances = default_tolerances();
        let consumer = tolerances.iter().find(|t| t.species_type == sylva_domain::SpeciesType::Consumer).unwrap();
        assert!(consumer.is_within_tolerance(500, 200_000, 200_000));
        assert!(!consumer.is_within_tolerance(50, 200_000, 200_000));
    }

    #[test]
    fn pioneer_survives_harsh_conditions() {
        let tolerances = default_tolerances();
        let pioneer = tolerances.iter().find(|t| t.species_type == sylva_domain::SpeciesType::Pioneer).unwrap();
        assert!(pioneer.is_within_tolerance(30, 10_000, 10_000));
    }

    #[test]
    fn stress_level_increases_with_deprivation() {
        let tolerances = default_tolerances();
        let consumer = tolerances.iter().find(|t| t.species_type == sylva_domain::SpeciesType::Consumer).unwrap();
        let low_stress = consumer.stress_level(500, 200_000, 200_000);
        let high_stress = consumer.stress_level(10, 10_000, 10_000);
        assert!(high_stress > low_stress);
    }
}
