//! Sylva P0 — Snapshot & Restoration
//!
//! Serializable world snapshots for deterministic state recovery.

use serde::{Deserialize, Serialize};
use sylva_domain::{DomainError, Tick, WorldId};
use sylva_soil::SoilProfile;
use std::collections::HashMap;
use super::{Link, Location, Region};

/// A complete snapshot of world state at a specific tick.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSnapshot {
    pub snapshot_id: String,
    pub world_id: WorldId,
    pub tick: Tick,
    pub state_digest: String,
    pub regions: HashMap<sylva_domain::RegionId, Region>,
    pub locations: HashMap<sylva_domain::LocationId, Location>,
    pub links: HashMap<String, Link>,
    pub soils: HashMap<String, SoilProfile>,
}

impl WorldSnapshot {
    /// Create a snapshot from current world state.
    pub fn capture(
        world_id: WorldId,
        tick: Tick,
        regions: HashMap<sylva_domain::RegionId, Region>,
        locations: HashMap<sylva_domain::LocationId, Location>,
        links: HashMap<String, Link>,
        soils: HashMap<String, SoilProfile>,
    ) -> Self {
        let state_digest = sylva_domain::sha256_hex(
            &serde_json::to_string(&(world_id.0.as_str(), tick.0)).unwrap().as_bytes()
        );
        let snapshot_id = format!("snapshot_{}_{}", world_id.0, tick.0);
        Self {
            snapshot_id,
            world_id,
            tick,
            state_digest,
            regions,
            locations,
            links,
            soils,
        }
    }

    /// Restore world state from this snapshot.
    pub fn restore(&self) -> Result<RestoredWorld, DomainError> {
        Ok(RestoredWorld {
            world_id: self.world_id.clone(),
            tick: self.tick,
            regions: self.regions.clone(),
            locations: self.locations.clone(),
            links: self.links.clone(),
            soils: self.soils.clone(),
            state_digest: self.state_digest.clone(),
        })
    }
}

/// Restored world state ready to be applied.
#[derive(Debug, Clone)]
pub struct RestoredWorld {
    pub world_id: WorldId,
    pub tick: Tick,
    pub regions: HashMap<sylva_domain::RegionId, Region>,
    pub locations: HashMap<sylva_domain::LocationId, Location>,
    pub links: HashMap<String, Link>,
    pub soils: HashMap<String, SoilProfile>,
    pub state_digest: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use sylva_domain::{RegionId, WorldId};
    use sylva_soil::{SoilType, SoilProfile};
    use sylva_domain::MicroRatio;
    use std::collections::HashMap;

    #[test]
    fn snapshot_capture_and_restore() {
        let mut regions = HashMap::new();
        regions.insert(
            RegionId("r1".into()),
            Region::new(RegionId("r1".into()), "test", super::super::RegionType::Sensory),
        );
        let mut locations = HashMap::new();
        locations.insert(
            sylva_domain::LocationId("l1".into()),
            Location::new(
                sylva_domain::LocationId("l1".into()),
                RegionId("r1".into()),
                "soil_1",
                "loc_1",
            ),
        );
        let mut soils = HashMap::new();
        soils.insert(
            "soil_1".into(),
            SoilProfile::new("soil_1", SoilType::Intermediate, 500_000, 500_000, 500_000, 500_000, MicroRatio::new(995_000).unwrap()).unwrap(),
        );
        let links = HashMap::new();

        let snapshot = WorldSnapshot::capture(
            WorldId("w1".into()),
            Tick::new(100),
            regions,
            locations,
            links,
            soils,
        );

        assert_eq!(snapshot.tick, Tick::new(100));
        assert_eq!(snapshot.world_id.0, "w1");
        assert!(!snapshot.state_digest.is_empty());

        let restored = snapshot.restore().unwrap();
        assert_eq!(restored.tick, Tick::new(100));
        assert_eq!(restored.regions.len(), 1);
        assert_eq!(restored.locations.len(), 1);
    }

    #[test]
    fn snapshot_digest_is_deterministic() {
        let snapshot1 = WorldSnapshot::capture(
            WorldId("w1".into()),
            Tick::new(50),
            HashMap::new(),
            HashMap::new(),
            HashMap::new(),
            HashMap::new(),
        );
        let snapshot2 = WorldSnapshot::capture(
            WorldId("w1".into()),
            Tick::new(50),
            HashMap::new(),
            HashMap::new(),
            HashMap::new(),
            HashMap::new(),
        );
        assert_eq!(snapshot1.state_digest, snapshot2.state_digest);
    }
}
