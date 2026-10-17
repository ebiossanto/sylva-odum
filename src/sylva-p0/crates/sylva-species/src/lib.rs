//! Sylva P0 — Species Strategies
//!
//! Deterministic behavioral policies for each functional species type.

pub mod selector;

use serde::{Deserialize, Serialize};
use sylva_domain::{DomainError, SpeciesType};
use sylva_ecoid::{DecisionContext, EcoidState, LocalPerception};

/// Action that an ecoid can propose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionType {
    AcceptTask,
    RejectTask,
    CreateLeaf,
    DropLeaf,
    SendResource,
    RequestResource,
    Migrate,
    EnterDormancy,
    Wake,
    CreateSeed,
    Germinate,
    FormRelation,
    BreakRelation,
    Quarantine,
    Decompose,
}

impl ActionType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AcceptTask => "ACCEPT_TASK",
            Self::RejectTask => "REJECT_TASK",
            Self::CreateLeaf => "CREATE_LEAF",
            Self::DropLeaf => "DROP_LEAF",
            Self::SendResource => "SEND_RESOURCE",
            Self::RequestResource => "REQUEST_RESOURCE",
            Self::Migrate => "MIGRATE",
            Self::EnterDormancy => "ENTER_DORMANCY",
            Self::Wake => "WAKE",
            Self::CreateSeed => "CREATE_SEED",
            Self::Germinate => "GERMINATE",
            Self::FormRelation => "FORM_RELATION",
            Self::BreakRelation => "BREAK_RELATION",
            Self::Quarantine => "QUARANTINE",
            Self::Decompose => "DECOMPOSE",
        }
    }
}

/// A candidate action with utility score.
#[derive(Debug, Clone)]
pub struct ActionCandidate {
    pub action_type: ActionType,
    pub utility: f64,
    pub target: Option<String>,
    pub cost: sylva_domain::ResourceUnits,
}

/// Species strategy trait — each species implements this.
pub trait SpeciesStrategy: Send + Sync {
    fn species_type(&self) -> SpeciesType;

    /// Evaluate the current state and propose candidate actions.
    fn evaluate(
        &self,
        ecoid: &EcoidState,
        perception: &LocalPerception,
        context: &DecisionContext,
    ) -> Result<Vec<ActionCandidate>, DomainError>;

    /// Calculate maintenance cost per tick.
    fn maintenance_cost(&self, ecoid: &EcoidState) -> sylva_domain::ResourceUnits;

    /// Check if this species can perform an action.
    fn can_perform(&self, action: &ActionType) -> bool;
}

// ─── Producer ───────────────────────────────────────────────────────────────

pub struct ProducerStrategy {
    pub config: SpeciesConfig,
}

impl SpeciesStrategy for ProducerStrategy {
    fn species_type(&self) -> SpeciesType { SpeciesType::Producer }

    fn evaluate(
        &self,
        ecoid: &EcoidState,
        perception: &LocalPerception,
        _context: &DecisionContext,
    ) -> Result<Vec<ActionCandidate>, DomainError> {
        let mut candidates = Vec::new();

        if !ecoid.can_act() { return Ok(candidates); }

        // Producers create leaves to sample observations
        if ecoid.energy.0 > self.config.min_energy_to_act {
            candidates.push(ActionCandidate {
                action_type: ActionType::CreateLeaf,
                utility: 0.6,
                target: None,
                cost: sylva_domain::ResourceUnits::new(100),
            });
        }

        // Producers send resources to nearby consumers
        if let Some(energy) = perception.local_resources.get("ENERGY") {
            if energy.0 > 500 {
                candidates.push(ActionCandidate {
                    action_type: ActionType::SendResource,
                    utility: 0.5,
                    target: None,
                    cost: sylva_domain::ResourceUnits::new(50),
                });
            }
        }

        // Producers can germinate new ecoids
        if ecoid.energy.0 > self.config.min_energy_to_reproduce {
            candidates.push(ActionCandidate {
                action_type: ActionType::Germinate,
                utility: 0.3,
                target: None,
                cost: sylva_domain::ResourceUnits::new(200),
            });
        }

        Ok(candidates)
    }

    fn maintenance_cost(&self, _ecoid: &EcoidState) -> sylva_domain::ResourceUnits {
        sylva_domain::ResourceUnits::new(50)
    }

    fn can_perform(&self, action: &ActionType) -> bool {
        matches!(action,
            ActionType::CreateLeaf |
            ActionType::SendResource |
            ActionType::RequestResource |
            ActionType::Germinate |
            ActionType::EnterDormancy |
            ActionType::Wake
        )
    }
}

// ─── Consumer ───────────────────────────────────────────────────────────────

pub struct ConsumerStrategy {
    pub config: SpeciesConfig,
}

impl SpeciesStrategy for ConsumerStrategy {
    fn species_type(&self) -> SpeciesType { SpeciesType::Consumer }

    fn evaluate(
        &self,
        ecoid: &EcoidState,
        perception: &LocalPerception,
        context: &DecisionContext,
    ) -> Result<Vec<ActionCandidate>, DomainError> {
        let mut candidates = Vec::new();

        if !ecoid.can_act() { return Ok(candidates); }

        // Consumers accept tasks
        if !perception.active_tasks.is_empty() && ecoid.energy.0 > self.config.min_energy_to_act {
            candidates.push(ActionCandidate {
                action_type: ActionType::AcceptTask,
                utility: 0.8,
                target: perception.active_tasks.first().cloned(),
                cost: sylva_domain::ResourceUnits::new(100),
            });
        }

        // Consumers request resources when low
        if ecoid.energy.0 < 200 {
            candidates.push(ActionCandidate {
                action_type: ActionType::RequestResource,
                utility: 0.7,
                target: None,
                cost: sylva_domain::ResourceUnits::new(10),
            });
        }

        // Consumers can produce fruits (results) after completing tasks
        if context.opportunity_level > 500_000 {
            candidates.push(ActionCandidate {
                action_type: ActionType::CreateSeed,
                utility: 0.4,
                target: None,
                cost: sylva_domain::ResourceUnits::new(150),
            });
        }

        Ok(candidates)
    }

    fn maintenance_cost(&self, _ecoid: &EcoidState) -> sylva_domain::ResourceUnits {
        sylva_domain::ResourceUnits::new(150)
    }

    fn can_perform(&self, action: &ActionType) -> bool {
        matches!(action,
            ActionType::AcceptTask |
            ActionType::RejectTask |
            ActionType::CreateLeaf |
            ActionType::DropLeaf |
            ActionType::SendResource |
            ActionType::RequestResource |
            ActionType::Migrate |
            ActionType::EnterDormancy |
            ActionType::Wake |
            ActionType::CreateSeed
        )
    }
}

// ─── Decomposer ─────────────────────────────────────────────────────────────

pub struct DecomposerStrategy {
    pub config: SpeciesConfig,
}

impl SpeciesStrategy for DecomposerStrategy {
    fn species_type(&self) -> SpeciesType { SpeciesType::Decomposer }

    fn evaluate(
        &self,
        ecoid: &EcoidState,
        perception: &LocalPerception,
        _context: &DecisionContext,
    ) -> Result<Vec<ActionCandidate>, DomainError> {
        let mut candidates = Vec::new();

        if !ecoid.can_act() { return Ok(candidates); }

        // Decomposers decompose waste
        if !perception.disturbances.is_empty() {
            candidates.push(ActionCandidate {
                action_type: ActionType::Decompose,
                utility: 0.9,
                target: perception.disturbances.first().cloned(),
                cost: sylva_domain::ResourceUnits::new(80),
            });
        }

        // Decomposers can recycle resources
        if let Some(waste) = perception.local_resources.get("WASTE") {
            if waste.0 > 0 {
                candidates.push(ActionCandidate {
                    action_type: ActionType::Decompose,
                    utility: 0.7,
                    target: None,
                    cost: sylva_domain::ResourceUnits::new(60),
                });
            }
        }

        Ok(candidates)
    }

    fn maintenance_cost(&self, _ecoid: &EcoidState) -> sylva_domain::ResourceUnits {
        sylva_domain::ResourceUnits::new(60)
    }

    fn can_perform(&self, action: &ActionType) -> bool {
        matches!(action,
            ActionType::Decompose |
            ActionType::EnterDormancy |
            ActionType::Wake
        )
    }
}

// ─── Mutualist ──────────────────────────────────────────────────────────────

pub struct MutualistStrategy {
    pub config: SpeciesConfig,
}

impl SpeciesStrategy for MutualistStrategy {
    fn species_type(&self) -> SpeciesType { SpeciesType::Mutualist }

    fn evaluate(
        &self,
        ecoid: &EcoidState,
        perception: &LocalPerception,
        _context: &DecisionContext,
    ) -> Result<Vec<ActionCandidate>, DomainError> {
        let mut candidates = Vec::new();

        if !ecoid.can_act() { return Ok(candidates); }

        // Mutualists transport resources between regions
        if !perception.nearby_ecoids.is_empty() {
            candidates.push(ActionCandidate {
                action_type: ActionType::SendResource,
                utility: 0.6,
                target: perception.nearby_ecoids.first().map(|e| e.0.clone()),
                cost: sylva_domain::ResourceUnits::new(40),
            });
        }

        // Mutualists form relations
        if perception.nearby_ecoids.len() > 1 {
            candidates.push(ActionCandidate {
                action_type: ActionType::FormRelation,
                utility: 0.5,
                target: None,
                cost: sylva_domain::ResourceUnits::new(30),
            });
        }

        Ok(candidates)
    }

    fn maintenance_cost(&self, _ecoid: &EcoidState) -> sylva_domain::ResourceUnits {
        sylva_domain::ResourceUnits::new(70)
    }

    fn can_perform(&self, action: &ActionType) -> bool {
        matches!(action,
            ActionType::SendResource |
            ActionType::RequestResource |
            ActionType::FormRelation |
            ActionType::BreakRelation |
            ActionType::Migrate |
            ActionType::EnterDormancy |
            ActionType::Wake
        )
    }
}

// ─── Defender ────────────────────────────────────────────────────────────────

pub struct DefenderStrategy {
    pub config: SpeciesConfig,
}

impl SpeciesStrategy for DefenderStrategy {
    fn species_type(&self) -> SpeciesType { SpeciesType::Defender }

    fn evaluate(
        &self,
        ecoid: &EcoidState,
        _perception: &LocalPerception,
        context: &DecisionContext,
    ) -> Result<Vec<ActionCandidate>, DomainError> {
        let mut candidates = Vec::new();

        if !ecoid.can_act() { return Ok(candidates); }

        // Defenders quarantine suspicious entities
        if context.threat_level > 700_000 {
            candidates.push(ActionCandidate {
                action_type: ActionType::Quarantine,
                utility: 0.95,
                target: None,
                cost: sylva_domain::ResourceUnits::new(120),
            });
        }

        // Defenders request resources for verification
        if context.threat_level > 300_000 {
            candidates.push(ActionCandidate {
                action_type: ActionType::RequestResource,
                utility: 0.4,
                target: None,
                cost: sylva_domain::ResourceUnits::new(20),
            });
        }

        Ok(candidates)
    }

    fn maintenance_cost(&self, _ecoid: &EcoidState) -> sylva_domain::ResourceUnits {
        sylva_domain::ResourceUnits::new(100)
    }

    fn can_perform(&self, action: &ActionType) -> bool {
        matches!(action,
            ActionType::Quarantine |
            ActionType::RequestResource |
            ActionType::SendResource |
            ActionType::EnterDormancy |
            ActionType::Wake
        )
    }
}

// ─── Pioneer ────────────────────────────────────────────────────────────────

pub struct PioneerStrategy {
    pub config: SpeciesConfig,
}

impl SpeciesStrategy for PioneerStrategy {
    fn species_type(&self) -> SpeciesType { SpeciesType::Pioneer }

    fn evaluate(
        &self,
        ecoid: &EcoidState,
        perception: &LocalPerception,
        _context: &DecisionContext,
    ) -> Result<Vec<ActionCandidate>, DomainError> {
        let mut candidates = Vec::new();

        if !ecoid.can_act() { return Ok(candidates); }

        // Pioneers migrate to explore
        if ecoid.energy.0 > self.config.min_energy_to_act {
            candidates.push(ActionCandidate {
                action_type: ActionType::Migrate,
                utility: 0.7,
                target: None,
                cost: sylva_domain::ResourceUnits::new(90),
            });
        }

        // Pioneers create seeds
        if ecoid.energy.0 > self.config.min_energy_to_reproduce {
            candidates.push(ActionCandidate {
                action_type: ActionType::CreateSeed,
                utility: 0.5,
                target: None,
                cost: sylva_domain::ResourceUnits::new(100),
            });
        }

        // Pioneers form connections
        if !perception.nearby_ecoids.is_empty() {
            candidates.push(ActionCandidate {
                action_type: ActionType::FormRelation,
                utility: 0.6,
                target: None,
                cost: sylva_domain::ResourceUnits::new(25),
            });
        }

        Ok(candidates)
    }

    fn maintenance_cost(&self, _ecoid: &EcoidState) -> sylva_domain::ResourceUnits {
        sylva_domain::ResourceUnits::new(40)
    }

    fn can_perform(&self, action: &ActionType) -> bool {
        matches!(action,
            ActionType::Migrate |
            ActionType::CreateSeed |
            ActionType::Germinate |
            ActionType::FormRelation |
            ActionType::SendResource |
            ActionType::RequestResource |
            ActionType::EnterDormancy |
            ActionType::Wake
        )
    }
}

// ─── Shared Config ──────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct SpeciesConfig {
    pub min_energy_to_act: u64,
    pub min_energy_to_reproduce: u64,
    pub max_leaves: u64,
    pub wind_sensitivity: f64,
}

impl Default for SpeciesConfig {
    fn default() -> Self {
        Self {
            min_energy_to_act: 100,
            min_energy_to_reproduce: 500,
            max_leaves: 5,
            wind_sensitivity: 0.5,
        }
    }
}

// ─── Factory ────────────────────────────────────────────────────────────────

pub fn create_strategy(species: SpeciesType, config: SpeciesConfig) -> Box<dyn SpeciesStrategy> {
    match species {
        SpeciesType::Producer => Box::new(ProducerStrategy { config }),
        SpeciesType::Consumer => Box::new(ConsumerStrategy { config }),
        SpeciesType::Decomposer => Box::new(DecomposerStrategy { config }),
        SpeciesType::Mutualist => Box::new(MutualistStrategy { config }),
        SpeciesType::Defender => Box::new(DefenderStrategy { config }),
        SpeciesType::Pioneer => Box::new(PioneerStrategy { config }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use crate::{ActionCandidate, ActionType};
    use sylva_domain::{EcoidId, LifecycleState, LineageId, RegionId, SpeciesType, Tick};
    use sylva_ecoid::{DecisionContext, EcoidState, LocalPerception};
    use std::collections::HashMap;

    fn create_test_ecoid(species: SpeciesType) -> EcoidState {
        let mut e = EcoidState::new(
            EcoidId("ecoid_test_01".into()),
            species,
            LineageId("lineage_01".into()),
            RegionId("region_cognitive".into()),
            sylva_domain::LocationId("loc_01".into()),
            Tick::new(0),
        );
        e.transition_to(LifecycleState::Germinating, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Active, Tick::new(0)).unwrap();
        e.add_energy(sylva_domain::ResourceUnits::new(1000));
        e
    }

    #[test]
    fn producer_can_create_leaves() {
        let strategy = create_strategy(SpeciesType::Producer, SpeciesConfig::default());
        assert!(strategy.can_perform(&ActionType::CreateLeaf));
        assert!(!strategy.can_perform(&ActionType::Decompose));
    }

    #[test]
    fn consumer_can_accept_tasks() {
        let strategy = create_strategy(SpeciesType::Consumer, SpeciesConfig::default());
        assert!(strategy.can_perform(&ActionType::AcceptTask));
    }

    #[test]
    fn decomposer_can_decompose() {
        let strategy = create_strategy(SpeciesType::Decomposer, SpeciesConfig::default());
        assert!(strategy.can_perform(&ActionType::Decompose));
    }

    #[test]
    fn defender_can_quarantine() {
        let strategy = create_strategy(SpeciesType::Defender, SpeciesConfig::default());
        assert!(strategy.can_perform(&ActionType::Quarantine));
    }

    #[test]
    fn pioneer_can_migrate() {
        let strategy = create_strategy(SpeciesType::Pioneer, SpeciesConfig::default());
        assert!(strategy.can_perform(&ActionType::Migrate));
    }

    #[test]
    fn each_species_has_different_maintenance_cost() {
        let strategies: Vec<Box<dyn SpeciesStrategy>> = vec![
            create_strategy(SpeciesType::Producer, SpeciesConfig::default()),
            create_strategy(SpeciesType::Consumer, SpeciesConfig::default()),
            create_strategy(SpeciesType::Pioneer, SpeciesConfig::default()),
        ];
        let ecoid = create_test_ecoid(SpeciesType::Producer);
        let costs: Vec<_> = strategies.iter().map(|s| s.maintenance_cost(&ecoid).0).collect();
        // Pioneer < Producer < Consumer in maintenance cost
        assert!(costs[2] < costs[0]); // Pioneer < Producer
        assert!(costs[0] < costs[1]); // Producer < Consumer
    }

    #[test]
    fn producer_evaluates_candidates() {
        let strategy = create_strategy(SpeciesType::Producer, SpeciesConfig::default());
        let ecoid = create_test_ecoid(SpeciesType::Producer);
        let perception = LocalPerception {
            tick: Tick::new(0),
            region_id: RegionId("region_sensory".into()),
            nearby_ecoids: vec![],
            local_resources: HashMap::new(),
            active_tasks: vec![],
            disturbances: vec![],
        };
        let context = DecisionContext {
            tick: Tick::new(0),
            world_seed: 1001,
            local_energy: sylva_domain::ResourceUnits::new(1000),
            local_compute: sylva_domain::ResourceUnits::new(500),
            local_memory: sylva_domain::ResourceUnits::new(200),
            threat_level: 0,
            opportunity_level: 0,
        };
        let candidates = strategy.evaluate(&ecoid, &perception, &context).unwrap();
        assert!(!candidates.is_empty());
        assert!(candidates.iter().any(|c| c.action_type == ActionType::CreateLeaf));
    }

    #[test]
    fn inactive_ecoid_produces_no_candidates() {
        let strategy = create_strategy(SpeciesType::Producer, SpeciesConfig::default());
        let mut ecoid = EcoidState::new(
            EcoidId("ecoid_dormant".into()),
            SpeciesType::Producer,
            LineageId("lineage_01".into()),
            RegionId("region_sensory".into()),
            sylva_domain::LocationId("loc_01".into()),
            Tick::new(0),
        );
        ecoid.transition_to(LifecycleState::Germinating, Tick::new(0)).unwrap();
        ecoid.transition_to(LifecycleState::Active, Tick::new(0)).unwrap();
        ecoid.transition_to(LifecycleState::Stressed, Tick::new(0)).unwrap();
        ecoid.transition_to(LifecycleState::Dormant, Tick::new(0)).unwrap();
        let perception = LocalPerception {
            tick: Tick::new(0),
            region_id: RegionId("region_sensory".into()),
            nearby_ecoids: vec![],
            local_resources: HashMap::new(),
            active_tasks: vec![],
            disturbances: vec![],
        };
        let context = DecisionContext {
            tick: Tick::new(0),
            world_seed: 1001,
            local_energy: sylva_domain::ResourceUnits::ZERO,
            local_compute: sylva_domain::ResourceUnits::ZERO,
            local_memory: sylva_domain::ResourceUnits::ZERO,
            threat_level: 0,
            opportunity_level: 0,
        };
        let candidates = strategy.evaluate(&ecoid, &perception, &context).unwrap();
        assert!(candidates.is_empty());
    }
}
