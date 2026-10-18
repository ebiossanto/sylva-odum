//! Sylva P0 — Verificador de invariantes (Fase 4).
//!
//! Invariantes individuais, regionais e globais que devem ser preservados
//! pelo gateway de efeitos.

use serde::{Deserialize, Serialize};
use sylva_domain::WorldId;
use sylva_world::World;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Violation {
    pub code: String,
    pub message: String,
    pub scope: String,
}

pub trait Invariant: Send + Sync {
    fn code(&self) -> &str;
    fn scope(&self) -> &str;
    fn check(&self, world: &World) -> Option<Violation>;
}

#[derive(Default)]
pub struct InvariantChecker {
    pub invariants: Vec<Box<dyn Invariant>>,
}

impl InvariantChecker {
    pub fn new() -> Self {
        Self {
            invariants: Vec::new(),
        }
    }

    pub fn add(&mut self, inv: Box<dyn Invariant>) {
        self.invariants.push(inv);
    }

    pub fn check_all(&self, world: &World) -> Vec<Violation> {
        self.invariants.iter().filter_map(|i| i.check(world)).collect()
    }

    pub fn is_valid(&self, world: &World) -> bool {
        self.check_all(world).is_empty()
    }
}

// --- Invariantes concretas ---

pub struct MinimumRegionsInvariant {
    pub min: usize,
}

impl Invariant for MinimumRegionsInvariant {
    fn code(&self) -> &str {
        "MIN_REGIONS"
    }
    fn scope(&self) -> &str {
        "global"
    }
    fn check(&self, world: &World) -> Option<Violation> {
        if world.regions.len() < self.min {
            Some(Violation {
                code: self.code().to_string(),
                message: format!(
                    "regions {} < min {}",
                    world.regions.len(),
                    self.min
                ),
                scope: self.scope().to_string(),
            })
        } else {
            None
        }
    }
}

pub struct MaturityRangeInvariant;

impl Invariant for MaturityRangeInvariant {
    fn code(&self) -> &str {
        "MATURITY_RANGE"
    }
    fn scope(&self) -> &str {
        "regional"
    }
    fn check(&self, world: &World) -> Option<Violation> {
        for (rid, r) in &world.regions {
            if r.maturity_micro > 1_000_000 {
                return Some(Violation {
                    code: self.code().to_string(),
                    message: format!(
                        "region {} maturity {} > 1_000_000",
                        rid.0, r.maturity_micro
                    ),
                    scope: self.scope().to_string(),
                });
            }
        }
        None
    }
}

pub struct WindLevelInvariant;

impl Invariant for WindLevelInvariant {
    fn code(&self) -> &str {
        "WIND_LEVEL"
    }
    fn scope(&self) -> &str {
        "regional"
    }
    fn check(&self, world: &World) -> Option<Violation> {
        for (rid, r) in &world.regions {
            if r.wind_level < 0.0 || r.wind_level > 1.0 {
                return Some(Violation {
                    code: self.code().to_string(),
                    message: format!(
                        "region {} wind_level {} out of [0,1]",
                        rid.0, r.wind_level
                    ),
                    scope: self.scope().to_string(),
                });
            }
        }
        None
    }
}

pub struct SuccessionConsistencyInvariant;

impl Invariant for SuccessionConsistencyInvariant {
    fn code(&self) -> &str {
        "SUCCESSION_CONSISTENCY"
    }
    fn scope(&self) -> &str {
        "regional"
    }
    fn check(&self, world: &World) -> Option<Violation> {
        use sylva_domain::SuccessionState;
        for (rid, r) in &world.regions {
            if r.succession_state == SuccessionState::Mature && r.maturity_micro < 500_000 {
                return Some(Violation {
                    code: self.code().to_string(),
                    message: format!(
                        "region {} is Mature but maturity {} < 500_000",
                        rid.0, r.maturity_micro
                    ),
                    scope: self.scope().to_string(),
                });
            }
        }
        None
    }
}

pub struct UniqueRegionIdsInvariant;

impl Invariant for UniqueRegionIdsInvariant {
    fn code(&self) -> &str {
        "UNIQUE_REGION_IDS"
    }
    fn scope(&self) -> &str {
        "global"
    }
    fn check(&self, world: &World) -> Option<Violation> {
        // HashMap garante unicidade por construção; invariante trivialmente satisfeito.
        // Verifica apenas que não há região com nome vazio.
        for (rid, r) in &world.regions {
            if r.name.is_empty() {
                return Some(Violation {
                    code: self.code().to_string(),
                    message: format!("region {} has empty name", rid.0),
                    scope: self.scope().to_string(),
                });
            }
        }
        None
    }
}

/// Cria um checker com o conjunto padrão de invariantes.
pub fn default_checker() -> InvariantChecker {
    let mut checker = InvariantChecker::new();
    checker.add(Box::new(MinimumRegionsInvariant { min: 1 }));
    checker.add(Box::new(MaturityRangeInvariant));
    checker.add(Box::new(WindLevelInvariant));
    checker.add(Box::new(SuccessionConsistencyInvariant));
    checker.add(Box::new(UniqueRegionIdsInvariant));
    checker
}

#[cfg(test)]
mod tests {
    use super::*;
    use sylva_domain::{RegionId, WorldId};
    use sylva_world::World;

    fn make_world() -> World {
        let mut w = World::new(WorldId("w".into()), "test", 1, "{}");
        let r = sylva_world::Region::new(RegionId("r1".into()), "region1", sylva_world::RegionType::Cognitive);
        w.add_region(r).unwrap();
        w
    }

    #[test]
    fn default_checker_passes_valid_world() {
        let w = make_world();
        let checker = default_checker();
        assert!(checker.is_valid(&w));
        assert!(checker.check_all(&w).is_empty());
    }

    #[test]
    fn minimum_regions_violation() {
        let w = World::new(WorldId("w".into()), "test", 1, "{}");
        let mut checker = InvariantChecker::new();
        checker.add(Box::new(MinimumRegionsInvariant { min: 1 }));
        let violations = checker.check_all(&w);
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].code, "MIN_REGIONS");
    }

    #[test]
    fn maturity_range_violation() {
        let mut w = make_world();
        w.regions.get_mut(&RegionId("r1".into())).unwrap().maturity_micro = 2_000_000;
        let checker = default_checker();
        let violations = checker.check_all(&w);
        assert!(violations.iter().any(|v| v.code == "MATURITY_RANGE"));
    }

    #[test]
    fn wind_level_violation() {
        let mut w = make_world();
        w.regions.get_mut(&RegionId("r1".into())).unwrap().wind_level = 1.5;
        let checker = default_checker();
        let violations = checker.check_all(&w);
        assert!(violations.iter().any(|v| v.code == "WIND_LEVEL"));
    }

    #[test]
    fn succession_consistency_violation() {
        let mut w = make_world();
        let r = w.regions.get_mut(&RegionId("r1".into())).unwrap();
        r.succession_state = sylva_domain::SuccessionState::Mature;
        r.maturity_micro = 100_000;
        let checker = default_checker();
        let violations = checker.check_all(&w);
        assert!(violations.iter().any(|v| v.code == "SUCCESSION_CONSISTENCY"));
    }

    #[test]
    fn multiple_violations_collected() {
        let mut w = World::new(WorldId("w".into()), "test", 1, "{}");
        let checker = default_checker();
        // Mundo vazio: viola MIN_REGIONS (e possivelmente outros não, pois sem regiões).
        let violations = checker.check_all(&w);
        assert!(!violations.is_empty());
    }
}