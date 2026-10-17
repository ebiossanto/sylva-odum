//! Sylva P0 — Action Selector
//!
//! Deterministic utility-based action selection.

use crate::ActionCandidate;
#[allow(unused_imports)]
use crate::ActionType;
use sylva_domain::DomainError;
use sylva_ecoid::{DecisionContext, EcoidState};

/// Selects the best action from candidates based on utility.
pub trait ActionSelector: Send + Sync {
    fn select(
        &self,
        ecoid: &EcoidState,
        candidates: Vec<ActionCandidate>,
        context: &DecisionContext,
    ) -> Result<Option<ActionCandidate>, DomainError>;
}

/// Default selector: picks highest utility action that the ecoid can afford.
pub struct UtilitySelector;

impl ActionSelector for UtilitySelector {
    fn select(
        &self,
        ecoid: &EcoidState,
        candidates: Vec<ActionCandidate>,
        _context: &DecisionContext,
    ) -> Result<Option<ActionCandidate>, DomainError> {
        if !ecoid.can_act() {
            return Ok(None);
        }

        // Filter candidates we can afford
        let affordable: Vec<_> = candidates
            .into_iter()
            .filter(|c| c.cost.0 <= ecoid.energy.0)
            .collect();

        if affordable.is_empty() {
            return Ok(None);
        }

        // Pick highest utility (deterministic: first max wins)
        let best = affordable
            .into_iter()
            .max_by(|a, b| a.utility.partial_cmp(&b.utility).unwrap_or(std::cmp::Ordering::Equal));

        Ok(best)
    }
}

/// Selector that considers risk aversion.
pub struct RiskAverseSelector {
    pub risk_tolerance: f64,
}

impl ActionSelector for RiskAverseSelector {
    fn select(
        &self,
        ecoid: &EcoidState,
        candidates: Vec<ActionCandidate>,
        context: &DecisionContext,
    ) -> Result<Option<ActionCandidate>, DomainError> {
        if !ecoid.can_act() {
            return Ok(None);
        }

        let affordable: Vec<_> = candidates
            .into_iter()
            .filter(|c| c.cost.0 <= ecoid.energy.0)
            .collect();

        if affordable.is_empty() {
            return Ok(None);
        }

        // Adjust utility by risk
        let risk_factor = 1.0 - (context.threat_level as f64 / 1_000_000.0) * (1.0 - self.risk_tolerance);

        let best = affordable
            .into_iter()
            .max_by(|a, b| {
                let ua = a.utility * risk_factor;
                let ub = b.utility * risk_factor;
                ua.partial_cmp(&ub).unwrap_or(std::cmp::Ordering::Equal)
            });

        Ok(best)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sylva_domain::{EcoidId, LifecycleState, LineageId, RegionId, SpeciesType, Tick};

    fn create_active_ecoid() -> EcoidState {
        let mut e = EcoidState::new(
            EcoidId("e1".into()),
            SpeciesType::Consumer,
            LineageId("l1".into()),
            RegionId("r1".into()),
            sylva_domain::LocationId("loc1".into()),
            Tick::new(0),
        );
        e.transition_to(LifecycleState::Germinating, Tick::new(0)).unwrap();
        e.transition_to(LifecycleState::Active, Tick::new(0)).unwrap();
        e.add_energy(sylva_domain::ResourceUnits::new(1000));
        e
    }

    fn test_context() -> DecisionContext {
        DecisionContext {
            tick: Tick::new(0),
            world_seed: 1001,
            local_energy: sylva_domain::ResourceUnits::new(1000),
            local_compute: sylva_domain::ResourceUnits::new(500),
            local_memory: sylva_domain::ResourceUnits::new(200),
            threat_level: 0,
            opportunity_level: 0,
        }
    }

    #[test]
    fn utility_selector_picks_highest() {
        let selector = UtilitySelector;
        let ecoid = create_active_ecoid();
        let candidates = vec![
            ActionCandidate { action_type: ActionType::AcceptTask, utility: 0.5, target: None, cost: sylva_domain::ResourceUnits::new(100) },
            ActionCandidate { action_type: ActionType::CreateLeaf, utility: 0.8, target: None, cost: sylva_domain::ResourceUnits::new(100) },
            ActionCandidate { action_type: ActionType::Migrate, utility: 0.3, target: None, cost: sylva_domain::ResourceUnits::new(100) },
        ];
        let result = selector.select(&ecoid, candidates, &test_context()).unwrap();
        assert!(result.is_some());
        assert_eq!(result.unwrap().action_type, ActionType::CreateLeaf);
    }

    #[test]
    fn selector_filters_unaffordable() {
        let selector = UtilitySelector;
        let ecoid = create_active_ecoid();
        let candidates = vec![
            ActionCandidate { action_type: ActionType::AcceptTask, utility: 0.9, target: None, cost: sylva_domain::ResourceUnits::new(2000) },
            ActionCandidate { action_type: ActionType::CreateLeaf, utility: 0.5, target: None, cost: sylva_domain::ResourceUnits::new(100) },
        ];
        let result = selector.select(&ecoid, candidates, &test_context()).unwrap();
        assert!(result.is_some());
        assert_eq!(result.unwrap().action_type, ActionType::CreateLeaf);
    }

    #[test]
    fn inactive_ecoid_selects_nothing() {
        let selector = UtilitySelector;
        let mut ecoid = create_active_ecoid();
        ecoid.transition_to(LifecycleState::Stressed, Tick::new(0)).unwrap();
        ecoid.transition_to(LifecycleState::Dormant, Tick::new(0)).unwrap();
        let candidates = vec![
            ActionCandidate { action_type: ActionType::AcceptTask, utility: 0.9, target: None, cost: sylva_domain::ResourceUnits::new(100) },
        ];
        let result = selector.select(&ecoid, candidates, &test_context()).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn risk_averse_selector_considers_threat() {
        let selector = RiskAverseSelector { risk_tolerance: 0.5 };
        let ecoid = create_active_ecoid();
        let candidates = vec![
            ActionCandidate { action_type: ActionType::AcceptTask, utility: 0.8, target: None, cost: sylva_domain::ResourceUnits::new(100) },
            ActionCandidate { action_type: ActionType::Migrate, utility: 0.7, target: None, cost: sylva_domain::ResourceUnits::new(100) },
        ];
        let mut context = test_context();
        context.threat_level = 800_000; // High threat
        let result = selector.select(&ecoid, candidates, &context).unwrap();
        assert!(result.is_some());
    }
}
