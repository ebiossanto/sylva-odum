//! Sylva P0 — Soil Profiles
//!
//! Defines soil types and their computational characteristics.

use serde::{Deserialize, Serialize};
use sylva_domain::{DomainError, MicroRatio};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SoilType {
    Rich,
    Intermediate,
    Shallow,
    Degraded,
    Toxic,
}

impl SoilType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rich => "RICH",
            Self::Intermediate => "INTERMEDIATE",
            Self::Shallow => "SHALLOW",
            Self::Degraded => "DEGRADED",
            Self::Toxic => "TOXIC",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoilProfile {
    pub soil_id: String,
    pub soil_type: SoilType,
    pub compute_capacity: u64,
    pub memory_capacity: u64,
    pub energy_capacity: u64,
    pub bandwidth_capacity: u64,
    pub reliability_micro: MicroRatio,
}

impl SoilProfile {
    pub fn new(
        soil_id: impl Into<String>,
        soil_type: SoilType,
        compute: u64,
        memory: u64,
        energy: u64,
        bandwidth: u64,
        reliability: MicroRatio,
    ) -> Result<Self, DomainError> {
        Ok(Self {
            soil_id: soil_id.into(),
            soil_type,
            compute_capacity: compute,
            memory_capacity: memory,
            energy_capacity: energy,
            bandwidth_capacity: bandwidth,
            reliability_micro: reliability,
        })
    }

    /// Calculate fitness of a species on this soil (0.0 to 1.0).
    pub fn fitness(&self, species_needs: &SpeciesSoilNeeds) -> f64 {
        let compute_fit = if species_needs.min_compute == 0 {
            1.0
        } else {
            (self.compute_capacity as f64 / species_needs.min_compute as f64).min(1.0)
        };
        let memory_fit = if species_needs.min_memory == 0 {
            1.0
        } else {
            (self.memory_capacity as f64 / species_needs.min_memory as f64).min(1.0)
        };
        let energy_fit = if species_needs.min_energy == 0 {
            1.0
        } else {
            (self.energy_capacity as f64 / species_needs.min_energy as f64).min(1.0)
        };
        let reliability_fit = self.reliability_micro.as_f64();

        (compute_fit * 0.3 + memory_fit * 0.3 + energy_fit * 0.2 + reliability_fit * 0.2)
            .clamp(0.0, 1.0)
    }
}

/// Minimum resource needs of a species to thrive on a soil.
#[derive(Debug, Clone, Copy)]
pub struct SpeciesSoilNeeds {
    pub min_compute: u64,
    pub min_memory: u64,
    pub min_energy: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rich_soil() -> SoilProfile {
        SoilProfile::new(
            "soil_rich_01",
            SoilType::Rich,
            1_000_000,
            1_000_000,
            1_000_000,
            1_000_000,
            MicroRatio::new(999_000).unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn rich_soil_high_fitness() {
        let soil = rich_soil();
        let needs = SpeciesSoilNeeds { min_compute: 500_000, min_memory: 500_000, min_energy: 500_000 };
        assert!(soil.fitness(&needs) > 0.9);
    }

    #[test]
    fn poor_soil_low_fitness() {
        let soil = SoilProfile::new(
            "soil_shallow_01",
            SoilType::Shallow,
            100_000,
            100_000,
            100_000,
            100_000,
            MicroRatio::new(980_000).unwrap(),
        )
        .unwrap();
        let needs = SpeciesSoilNeeds { min_compute: 1_000_000, min_memory: 1_000_000, min_energy: 1_000_000 };
        assert!(soil.fitness(&needs) < 0.5);
    }

    #[test]
    fn soil_type_as_str() {
        assert_eq!(SoilType::Rich.as_str(), "RICH");
        assert_eq!(SoilType::Shallow.as_str(), "SHALLOW");
    }
}
