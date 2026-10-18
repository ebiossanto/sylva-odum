//! Sylva P0 — World State
//!
//! Topologia do mundo: regiões, localidades, enlaces e estado global.

pub mod snapshot;

use serde::{Deserialize, Serialize};
use sylva_domain::{DomainError, RegionId, Tick, WorldId, WorldState};
use sylva_soil::{SoilProfile, SoilType};
use std::collections::HashMap;
#[allow(unused_imports)]
use sylva_domain::SuccessionState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegionType {
    Sensory,
    Cognitive,
    Memory,
    Metabolic,
}

impl RegionType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sensory => "SENSORY",
            Self::Cognitive => "COGNITIVE",
            Self::Memory => "MEMORY",
            Self::Metabolic => "METABOLIC",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocationStatus {
    Active,
    Stressed,
    Isolated,
    Failed,
}

impl LocationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Stressed => "STRESSED",
            Self::Isolated => "ISOLATED",
            Self::Failed => "FAILED",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkStatus {
    Active,
    Degraded,
    Partitioned,
    Failed,
}

impl LinkStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Degraded => "DEGRADED",
            Self::Partitioned => "PARTITIONED",
            Self::Failed => "FAILED",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Region {
    pub region_id: RegionId,
    pub name: String,
    pub region_type: RegionType,
    pub succession_state: sylva_domain::SuccessionState,
    pub maturity_micro: u32,
    pub policy_version: u64,
    pub version: u64,
    /// Nível de vento/perturbação ambiental (0.0 = calmo, 1.0 = tempestade).
    #[serde(default)]
    pub wind_level: f64,
}

impl Region {
    pub fn new(region_id: RegionId, name: impl Into<String>, region_type: RegionType) -> Self {
        Self {
            region_id,
            name: name.into(),
            region_type,
            succession_state: sylva_domain::SuccessionState::Developing,
            maturity_micro: 0,
            policy_version: 1,
            version: 1,
            wind_level: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub location_id: sylva_domain::LocationId,
    pub region_id: RegionId,
    pub soil_id: String,
    pub name: String,
    pub elevation: u32,
    pub pressure_micro: u32,
    pub status: LocationStatus,
    pub version: u64,
}

impl Location {
    pub fn new(
        location_id: sylva_domain::LocationId,
        region_id: RegionId,
        soil_id: impl Into<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            location_id,
            region_id,
            soil_id: soil_id.into(),
            name: name.into(),
            elevation: 0,
            pressure_micro: 0,
            status: LocationStatus::Active,
            version: 1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub link_id: String,
    pub source_location_id: sylva_domain::LocationId,
    pub target_location_id: sylva_domain::LocationId,
    pub latency_ticks: u64,
    pub capacity: u64,
    pub reliability_micro: u32,
    pub trust_cost_micro: u32,
    pub semantic_cost_micro: u32,
    pub status: LinkStatus,
    pub bidirectional: bool,
    pub version: u64,
}

impl Link {
    pub fn new(
        link_id: impl Into<String>,
        source: sylva_domain::LocationId,
        target: sylva_domain::LocationId,
        bidirectional: bool,
    ) -> Self {
        Self {
            link_id: link_id.into(),
            source_location_id: source,
            target_location_id: target,
            latency_ticks: 1,
            capacity: 1000,
            reliability_micro: 999_000,
            trust_cost_micro: 0,
            semantic_cost_micro: 0,
            status: LinkStatus::Active,
            bidirectional,
            version: 1,
        }
    }

    /// Calculate effective ecological distance.
    pub fn ecological_distance(&self) -> f64 {
        let network_cost = self.latency_ticks as f64;
        let semantic_cost = self.semantic_cost_micro as f64 / 1_000_000.0;
        let trust_cost = self.trust_cost_micro as f64 / 1_000_000.0;
        let economic_cost = 1.0 / (self.capacity as f64 + 1.0);
        let reliability_factor = 1.0 - (self.reliability_micro as f64 / 1_000_000.0);
        network_cost + semantic_cost + trust_cost + economic_cost + reliability_factor
    }
}

/// The complete world state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct World {
    pub world_id: WorldId,
    pub name: String,
    pub seed: u64,
    pub current_tick: Tick,
    pub state: WorldState,
    pub config_json: String,
    pub config_digest: String,
    pub regions: HashMap<RegionId, Region>,
    pub locations: HashMap<sylva_domain::LocationId, Location>,
    pub links: HashMap<String, Link>,
    pub soils: HashMap<String, SoilProfile>,
    /// Rede micelial (anti-entropia) — resumos por região.
    pub mycelium: sylva_mycelium::MyceliumNetwork,
    /// Agregador de métricas (Fase 11).
    pub metrics: sylva_metrics::MetricsAggregator,
}

impl World {
    pub fn new(world_id: WorldId, name: impl Into<String>, seed: u64, config_json: impl Into<String>) -> Self {
        let config_json = config_json.into();
        let config_digest = sylva_domain::sha256_hex(config_json.as_bytes());
        Self {
            world_id,
            name: name.into(),
            seed,
            current_tick: Tick::new(0),
            state: WorldState::Created,
            config_json: config_json.into(),
            config_digest,
            regions: HashMap::new(),
            locations: HashMap::new(),
            links: HashMap::new(),
            soils: HashMap::new(),
            mycelium: sylva_mycelium::MyceliumNetwork::new(),
            metrics: sylva_metrics::MetricsAggregator::new(),
        }
    }

    pub fn add_region(&mut self, region: Region) -> Result<(), DomainError> {
        if self.regions.contains_key(&region.region_id) {
            return Err(DomainError::InvalidConfiguration(format!(
                "region {} already exists", region.region_id.0
            )));
        }
        self.regions.insert(region.region_id.clone(), region);
        Ok(())
    }

    /// Define o nível de vento/perturbação em todas as regiões.
    pub fn set_wind(&mut self, level: f64) {
        let level = level.clamp(0.0, 1.0);
        for region in self.regions.values_mut() {
            region.wind_level = level;
            region.version += 1;
        }
    }

    /// Nível de vento de uma região (0.0 se inexistente).
    pub fn wind_level(&self, region_id: &RegionId) -> f64 {
        self.regions.get(region_id).map(|r| r.wind_level).unwrap_or(0.0)
    }

    // --- Micélio (Fase 7) ---

    /// Sincroniza a rede micelial com o estado atual do mundo: cria/atualiza
    /// um nó por região, com resumo derivado da região (maturidade, locais).
    pub fn sync_mycelium(&mut self) {
        for (rid, region) in &self.regions {
            let location_count = self
                .locations
                .values()
                .filter(|l| l.region_id == *rid)
                .count() as u64;
            let summary = sylva_mycelium::ResourceSummary {
                region_id: rid.0.clone(),
                total_energy: region.maturity_micro as u64,
                total_compute: region.version,
                total_memory: region.policy_version,
                ecoid_count: location_count,
                digest: region.version,
            };
            let node = sylva_mycelium::MyceliumNode {
                region_id: rid.0.clone(),
                summary,
            };
            self.mycelium.register(node);
        }
    }

    pub fn mycelium_node(&self, region_id: &RegionId) -> Option<&sylva_mycelium::MyceliumNode> {
        self.mycelium.get(&region_id.0)
    }

    pub fn region_diff(&self, a: &RegionId, b: &RegionId) -> Vec<String> {
        self.mycelium.diff(&a.0, &b.0)
    }

    pub fn reconcile_regions(&mut self, target: &RegionId, source: &RegionId) -> bool {
        self.mycelium.reconcile(&target.0, &source.0)
    }

    // --- Métricas (Fase 11) ---

    /// Coleta métricas incrementais a partir do estado do mundo.
    pub fn collect_metrics(&mut self) {
        self.metrics.increment("regions", self.regions.len() as u64);
        self.metrics.increment("locations", self.locations.len() as u64);
        self.metrics.increment("links", self.links.len() as u64);
        self.metrics.increment("soils", self.soils.len() as u64);
        for region in self.regions.values() {
            self.metrics
                .increment(&format!("succession_{}", region.succession_state.as_str()), 1);
            self.metrics.add("maturity_micro", region.maturity_micro as f64);
        }
        self.metrics
            .record_series("regions", self.current_tick.0, self.regions.len() as f64);
        self.metrics
            .record_series("locations", self.current_tick.0, self.locations.len() as f64);
    }

    /// Cria um checkpoint determinístico do estado atual.
    pub fn checkpoint(&self) -> sylva_metrics::Checkpoint {
        let digest = sylva_domain::sha256_hex(
            format!(
                "{}:{}:{}",
                self.world_id.0,
                self.current_tick.0,
                self.config_digest
            )
            .as_bytes(),
        );
        sylva_metrics::Checkpoint::new(self.current_tick.0, digest, self.metrics.clone())
    }

    /// Exporta métricas como CSV.
    pub fn export_metrics_csv(&self) -> String {
        self.metrics.export_csv()
    }

    /// Exporta métricas como JSON.
    pub fn export_metrics_json(&self) -> String {
        self.metrics.export_json()
    }

    pub fn add_location(&mut self, location: Location) -> Result<(), DomainError> {
        if self.locations.contains_key(&location.location_id) {
            return Err(DomainError::InvalidConfiguration(format!(
                "location {} already exists", location.location_id.0
            )));
        }
        if !self.regions.contains_key(&location.region_id) {
            return Err(DomainError::InvalidConfiguration(format!(
                "region {} does not exist", location.region_id.0
            )));
        }
        self.locations.insert(location.location_id.clone(), location);
        Ok(())
    }

    pub fn add_link(&mut self, link: Link) -> Result<(), DomainError> {
        if self.links.contains_key(&link.link_id) {
            return Err(DomainError::InvalidConfiguration(format!(
                "link {} already exists", link.link_id
            )));
        }
        if !self.locations.contains_key(&link.source_location_id) {
            return Err(DomainError::InvalidConfiguration(format!(
                "source location {} does not exist", link.source_location_id.0
            )));
        }
        if !self.locations.contains_key(&link.target_location_id) {
            return Err(DomainError::InvalidConfiguration(format!(
                "target location {} does not exist", link.target_location_id.0
            )));
        }
        self.links.insert(link.link_id.clone(), link);
        Ok(())
    }

    pub fn add_soil(&mut self, soil: SoilProfile) -> Result<(), DomainError> {
        if self.soils.contains_key(&soil.soil_id) {
            return Err(DomainError::InvalidConfiguration(format!(
                "soil {} already exists", soil.soil_id
            )));
        }
        self.soils.insert(soil.soil_id.clone(), soil);
        Ok(())
    }

    /// Validate world topology.
    pub fn validate_topology(&self) -> Result<(), DomainError> {
        if self.regions.is_empty() {
            return Err(DomainError::InvalidConfiguration("world has no regions".into()));
        }
        if self.locations.is_empty() {
            return Err(DomainError::InvalidConfiguration("world has no locations".into()));
        }
        // Check all locations have valid soil
        for loc in self.locations.values() {
            if !self.soils.contains_key(&loc.soil_id) {
                return Err(DomainError::InvalidConfiguration(format!(
                    "location {} references unknown soil {}", loc.name, loc.soil_id
                )));
            }
        }
        // Check all links reference valid locations
        for link in self.links.values() {
            if !self.locations.contains_key(&link.source_location_id) {
                return Err(DomainError::InvalidConfiguration(format!(
                    "link {} references unknown source {}", link.link_id, link.source_location_id.0
                )));
            }
            if !self.locations.contains_key(&link.target_location_id) {
                return Err(DomainError::InvalidConfiguration(format!(
                    "link {} references unknown target {}", link.link_id, link.target_location_id.0
                )));
            }
        }
        Ok(())
    }

    /// Get all locations in a region.
    pub fn locations_in_region(&self, region_id: &RegionId) -> Vec<&Location> {
        self.locations.values().filter(|l| &l.region_id == region_id).collect()
    }

    /// Get all links connected to a location.
    pub fn links_for_location(&self, location_id: &sylva_domain::LocationId) -> Vec<&Link> {
        self.links.values().filter(|l| {
            &l.source_location_id == location_id || &l.target_location_id == location_id
        }).collect()
    }

    /// Advance world state to Running.
    pub fn start(&mut self) -> Result<(), DomainError> {
        if self.state != WorldState::Created && self.state != WorldState::Paused {
            return Err(DomainError::InvalidStateTransition {
                from: self.state.as_str().to_string(),
                to: "RUNNING".into(),
            });
        }
        self.state = WorldState::Running;
        Ok(())
    }

    pub fn pause(&mut self) -> Result<(), DomainError> {
        if self.state != WorldState::Running {
            return Err(DomainError::InvalidStateTransition {
                from: self.state.as_str().to_string(),
                to: "PAUSED".into(),
            });
        }
        self.state = WorldState::Paused;
        Ok(())
    }
}

/// Configuration for creating a standard P0 world.
#[derive(Debug, Clone, Deserialize)]
pub struct WorldConfig {
    pub name: String,
    pub seed: u64,
    pub regions: Vec<RegionConfig>,
    pub locations_per_region: usize,
    pub links: Vec<(String, String, bool)>,
    pub soils: Vec<SoilConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegionConfig {
    pub name: String,
    pub region_type: RegionType,
    pub soil_type: SoilType,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SoilConfig {
    pub name: String,
    pub soil_type: SoilType,
    pub compute: u64,
    pub memory: u64,
    pub energy: u64,
    pub bandwidth: u64,
    pub reliability: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use sylva_domain::MicroRatio;


    fn create_test_world() -> World {
        let mut world = World::new(WorldId("world_test_01".into()), "test", 1001, "{}");

        // Add soils
        world.add_soil(SoilProfile::new(
            "soil_rich", SoilType::Rich, 1_000_000, 1_000_000, 1_000_000, 1_000_000,
            MicroRatio::new(999_000).unwrap(),
        ).unwrap()).unwrap();

        world.add_soil(SoilProfile::new(
            "soil_shallow", SoilType::Shallow, 100_000, 100_000, 100_000, 100_000,
            MicroRatio::new(980_000).unwrap(),
        ).unwrap()).unwrap();

        // Add regions
        world.add_region(Region::new(
            RegionId("region_sensory".into()), "sensory", RegionType::Sensory
        )).unwrap();
        world.add_region(Region::new(
            RegionId("region_cognitive".into()), "cognitive", RegionType::Cognitive
        )).unwrap();

        // Add locations
        world.add_location(Location::new(
            sylva_domain::LocationId("loc_01".into()),
            RegionId("region_sensory".into()),
            "soil_shallow",
            "sensor_01",
        )).unwrap();

        world.add_location(Location::new(
            sylva_domain::LocationId("loc_02".into()),
            RegionId("region_cognitive".into()),
            "soil_rich",
            "cog_01",
        )).unwrap();

        // Add link
        world.add_link(Link::new(
            "link_01",
            sylva_domain::LocationId("loc_01".into()),
            sylva_domain::LocationId("loc_02".into()),
            true,
        )).unwrap();

        world
    }

    #[test]
    fn world_creation() {
        let world = create_test_world();
        assert_eq!(world.regions.len(), 2);
        assert_eq!(world.locations.len(), 2);
        assert_eq!(world.links.len(), 1);
    }

    #[test]
    fn validate_topology_ok() {
        let world = create_test_world();
        assert!(world.validate_topology().is_ok());
    }

    #[test]
    fn validate_topology_fails_empty() {
        let world = World::new(WorldId("w1".into()), "empty", 1, "{}");
        assert!(world.validate_topology().is_err());
    }

    #[test]
    fn start_pause_transitions() {
        let mut world = create_test_world();
        assert!(world.start().is_ok());
        assert_eq!(world.state, WorldState::Running);
        assert!(world.pause().is_ok());
        assert_eq!(world.state, WorldState::Paused);
        assert!(world.start().is_ok());
        assert_eq!(world.state, WorldState::Running);
    }

    #[test]
    fn ecological_distance() {
        let link = Link::new(
            "l1",
            sylva_domain::LocationId("a".into()),
            sylva_domain::LocationId("b".into()),
            true,
        );
        let d = link.ecological_distance();
        assert!(d > 0.0);
    }

    #[test]
    fn duplicate_region_fails() {
        let mut world = create_test_world();
        let result = world.add_region(Region::new(
            RegionId("region_sensory".into()), "duplicate", RegionType::Sensory
        ));
        assert!(result.is_err());
    }
}
