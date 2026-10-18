//! Sylva P0 — Ecoid State & Lifecycle
//!
//! Individual agent state, lifecycle transitions, and local perception.

pub mod tolerance;

use serde::{Deserialize, Serialize};
use sylva_domain::{DomainError, EcoidId, LifecycleState, LineageId, RegionId, SpeciesType, Tick};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability {
    pub capability_id: String,
    pub name: String,
    pub critical: bool,
    pub quality_micro: u32,
    pub capacity: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcoidState {
    pub ecoid_id: EcoidId,
    pub species_type: SpeciesType,
    pub lineage_id: LineageId,
    pub generation: u64,
    pub region_id: RegionId,
    pub location_id: sylva_domain::LocationId,
    pub lifecycle_state: LifecycleState,
    pub health_micro: u32,
    pub reputation_micro: u32,
    pub energy: sylva_domain::ResourceUnits,
    pub memory_usage: sylva_domain::ResourceUnits,
    pub compute_usage: sylva_domain::ResourceUnits,
    pub capabilities: Vec<Capability>,
    pub leaves: Vec<sylva_leaf::Leaf>,
    pub policy_version: u64,
    pub event_clock: u64,
    pub born_tick: Tick,
    pub died_tick: Option<Tick>,
    pub version: u64,
}

impl EcoidState {
    pub fn new(
        ecoid_id: EcoidId,
        species_type: SpeciesType,
        lineage_id: LineageId,
        region_id: RegionId,
        location_id: sylva_domain::LocationId,
        born_tick: Tick,
    ) -> Self {
        Self {
            ecoid_id,
            species_type,
            lineage_id,
            generation: 0,
            region_id,
            location_id,
            lifecycle_state: LifecycleState::Seed,
            health_micro: 1_000_000,
            reputation_micro: 500_000,
            energy: sylva_domain::ResourceUnits::ZERO,
            memory_usage: sylva_domain::ResourceUnits::ZERO,
            compute_usage: sylva_domain::ResourceUnits::ZERO,
            capabilities: Vec::new(),
            leaves: Vec::new(),
            policy_version: 1,
            event_clock: 0,
            born_tick,
            died_tick: None,
            version: 1,
        }
    }

    /// Attempt a lifecycle transition.
    pub fn transition_to(&mut self, new_state: LifecycleState, current_tick: Tick) -> Result<(), DomainError> {
        if !self.is_valid_transition(new_state) {
            return Err(DomainError::InvalidStateTransition {
                from: self.lifecycle_state.as_str().to_string(),
                to: new_state.as_str().to_string(),
            });
        }
        if new_state == LifecycleState::Dead {
            self.died_tick = Some(current_tick);
        }
        self.lifecycle_state = new_state;
        self.version += 1;
        Ok(())
    }

    fn is_valid_transition(&self, new_state: LifecycleState) -> bool {
        use LifecycleState::*;
        match (self.lifecycle_state, new_state) {
            (Seed, Germinating) => true,
            (Germinating, Active) => true,
            (Active, Stressed) => true,
            (Stressed, Active) => true,
            (Stressed, Dormant) => true,
            (Stressed, Degraded) => true,
            (Degraded, Active) => true,
            (Degraded, Quarantined) => true,
            (Degraded, Decomposing) => true,
            (Dormant, Active) => true,
            (Dormant, Decomposing) => true,
            (Quarantined, Active) => true,
            (Quarantined, Decomposing) => true,
            (Decomposing, Dead) => true,
            (Dead, _) => false,
            _ => false,
        }
    }

    pub fn can_act(&self) -> bool {
        self.lifecycle_state.can_act()
    }

    pub fn is_alive(&self) -> bool {
        self.lifecycle_state != LifecycleState::Dead
    }

    // --- Folhas (Fase 5) ---

    /// Adiciona uma folha (processo temporário) ao ecóide.
    pub fn add_leaf(&mut self, leaf: sylva_leaf::Leaf) {
        self.leaves.push(leaf);
        self.version += 1;
    }

    /// Número de folhas ativas servindo a função `function_id`.
    pub fn leaves_of_function(&self, function_id: &str) -> usize {
        self.leaves
            .iter()
            .filter(|l| l.state == sylva_leaf::LeafState::Active && l.function_id == function_id)
            .count()
    }

    /// Descarta folhas sob vento, respeitando redundância mínima por função.
    /// Retorna as folhas descartadas (marcadas como `Shed`).
    pub fn shed_leaves(&mut self, wind: f64, min_redundancy: usize) -> Vec<sylva_leaf::Leaf> {
        // Calcula pressão de abscisão por folha ativa.
        let mut pressures: Vec<(usize, f64)> = self
            .leaves
            .iter()
            .enumerate()
            .filter(|(_, l)| l.state == sylva_leaf::LeafState::Active)
            .map(|(i, l)| {
                let red = self.leaves_of_function(&l.function_id) as f64;
                let k = if red > 1.0 { red } else { 1.0 };
                let p = sylva_leaf::abscission_pressure(l, wind, 1.0, 0.1, 1.0, 0.5, 0.5, k);
                (i, p)
            })
            .collect();
        // Ordena por pressão decrescente.
        pressures.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let mut shed = Vec::new();
        for (idx, p) in &pressures {
            if *p <= 0.0 {
                break;
            }
            let fid = self.leaves[*idx].function_id.clone();
            let current_red = self.leaves_of_function(&fid);
            // Só descarta se a redundância permanecer >= min_redundancy.
            if current_red > min_redundancy {
                self.leaves[*idx].state = sylva_leaf::LeafState::Shed;
                shed.push(self.leaves[*idx].clone());
            }
        }
        if !shed.is_empty() {
            self.version += 1;
        }
        shed
    }

    /// Regenera folhas descartadas (marca como Active novamente).
    pub fn regenerate_leaves(&mut self) {
        for leaf in self.leaves.iter_mut() {
            if leaf.state == sylva_leaf::LeafState::Shed {
                leaf.state = sylva_leaf::LeafState::Active;
                leaf.age = 0;
            }
        }
        self.version += 1;
    }

    /// Pressão de abscisão de uma folha específica.
    pub fn abscission_pressure_of(&self, index: usize, wind: f64) -> Option<f64> {
        self.leaves.get(index).map(|l| {
            let red = self.leaves_of_function(&l.function_id) as f64;
            let k = if red > 1.0 { red } else { 1.0 };
            sylva_leaf::abscission_pressure(l, wind, 1.0, 0.1, 1.0, 0.5, 0.5, k)
        })
    }

    /// Apply energy cost, potentially changing lifecycle state.
    pub fn apply_energy_cost(&mut self, cost: sylva_domain::ResourceUnits) {
        self.energy = self.energy.saturating_sub(cost);
        if self.energy.0 == 0 && self.lifecycle_state.can_act() {
            self.lifecycle_state = LifecycleState::Dormant;
        }
    }

    /// Add energy, potentially waking from dormancy.
    pub fn add_energy(&mut self, amount: sylva_domain::ResourceUnits) {
        self.energy = self.energy.saturating_add(amount);
        if self.lifecycle_state == LifecycleState::Dormant && self.energy.0 > 0 {
            self.lifecycle_state = LifecycleState::Active;
        }
    }
}

/// Local perception of an ecoid (limited view).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalPerception {
    pub tick: Tick,
    pub region_id: RegionId,
    pub nearby_ecoids: Vec<EcoidId>,
    pub local_resources: HashMap<String, sylva_domain::ResourceUnits>,
    pub active_tasks: Vec<String>,
    pub disturbances: Vec<String>,
}

/// Decision context for action selection.
#[derive(Debug, Clone)]
pub struct DecisionContext {
    pub tick: Tick,
    pub world_seed: u64,
    pub local_energy: sylva_domain::ResourceUnits,
    pub local_compute: sylva_domain::ResourceUnits,
    pub local_memory: sylva_domain::ResourceUnits,
    pub threat_level: u32,
    pub opportunity_level: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_ecoid() -> EcoidState {
        EcoidState::new(
            EcoidId("ecoid_01".into()),
            SpeciesType::Consumer,
            LineageId("lineage_01".into()),
            RegionId("region_cognitive".into()),
            sylva_domain::LocationId("loc_01".into()),
            Tick::new(0),
        )
    }

    #[test]
    fn lifecycle_seed_to_active() {
        let mut e = create_test_ecoid();
        assert_eq!(e.lifecycle_state, LifecycleState::Seed);
        e.transition_to(LifecycleState::Germinating, Tick::new(0)).unwrap();
        assert_eq!(e.lifecycle_state, LifecycleState::Germinating);
        e.transition_to(LifecycleState::Active, Tick::new(0)).unwrap();
        assert_eq!(e.lifecycle_state, LifecycleState::Active);
        assert!(e.can_act());
    }

    #[test]
    fn lifecycle_stressed_to_dormant() {
        let mut e = create_test_ecoid();
        e.transition_to(LifecycleState::Germinating, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Active, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Stressed, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Dormant, Tick::new(0)).unwrap();
        assert_eq!(e.lifecycle_state, LifecycleState::Dormant);
        assert!(!e.can_act());
    }

    #[test]
    fn lifecycle_dead_is_terminal() {
        let mut e = create_test_ecoid();
        e.transition_to(LifecycleState::Germinating, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Active, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Stressed, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Degraded, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Decomposing, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Dead, Tick::new(0)).unwrap();
        assert!(!e.is_alive());
        assert!(e.transition_to(LifecycleState::Active, Tick::new(0)).is_err());
    }

    #[test]
    fn invalid_transition_fails() {
        let mut e = create_test_ecoid();
        assert!(e.transition_to(LifecycleState::Active, Tick::new(0)).is_err());
        assert!(e.transition_to(LifecycleState::Dead, Tick::new(0)).is_err());
    }

    #[test]
    fn energy_depletion_triggers_dormancy() {
        let mut e = create_test_ecoid();
        e.transition_to(LifecycleState::Germinating, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Active, Tick::new(0)).unwrap();
        e.add_energy(sylva_domain::ResourceUnits::new(100));
        e.apply_energy_cost(sylva_domain::ResourceUnits::new(100));
        assert_eq!(e.lifecycle_state, LifecycleState::Dormant);
    }

    #[test]
    fn energy_replenishment_wakes_from_dormancy() {
        let mut e = create_test_ecoid();
        e.transition_to(LifecycleState::Germinating, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Active, Tick::new(0)).unwrap();
        e.add_energy(sylva_domain::ResourceUnits::new(100));
        e.apply_energy_cost(sylva_domain::ResourceUnits::new(100));
        assert_eq!(e.lifecycle_state, LifecycleState::Dormant);
        e.add_energy(sylva_domain::ResourceUnits::new(50));
        assert_eq!(e.lifecycle_state, LifecycleState::Active);
    }

    #[test]
    fn version_increases_on_transition() {
        let mut e = create_test_ecoid();
        let v0 = e.version;
        e.transition_to(LifecycleState::Germinating, Tick::new(0)).unwrap();
        assert!(e.version > v0);
    }

    #[test]
    fn died_tick_set_correctly() {
        let mut e = create_test_ecoid();
        e.transition_to(LifecycleState::Germinating, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Active, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Stressed, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Degraded, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Decomposing, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Dead, Tick::new(42)).unwrap();
        assert_eq!(e.died_tick, Some(Tick::new(42)));
    }
}
