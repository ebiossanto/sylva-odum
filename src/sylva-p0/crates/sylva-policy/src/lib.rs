//! Sylva P0 — Política versionada (Fase 4).
//!
//! Regras constitucionais versionadas: ações permitidas, limites de recurso,
//! limites estruturais. A política é a "constituição" do organismo.

use serde::{Deserialize, Serialize};

/// Proposta de ação submetida ao gateway.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionProposal {
    pub proposal_id: String,
    pub ecoid_id: String,
    pub region_id: String,
    pub action_type: String,
    pub resource_cost: u64,
    pub tick: u64,
}

/// Uma regra de política.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PolicyRule {
    MaxResourceCost(u64),
    MaxRegions(u64),
    AllowedAction(String),
    DenyAction(String),
}

/// Política versionada do organismo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Policy {
    pub version: u64,
    pub rules: Vec<PolicyRule>,
}

impl Policy {
    pub fn new(version: u64) -> Self {
        Self {
            version,
            rules: Vec::new(),
        }
    }

    pub fn default_policy() -> Self {
        Self {
            version: 1,
            rules: vec![PolicyRule::MaxResourceCost(1000)],
        }
    }

    pub fn with_rule(mut self, rule: PolicyRule) -> Self {
        self.rules.push(rule);
        self
    }
}

/// Decisão da política.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyDecision {
    Authorize,
    Reject(String),
}

/// Motor de política: avalia propostas contra as regras.
pub struct PolicyEngine {
    pub policy: Policy,
}

impl PolicyEngine {
    pub fn new(policy: Policy) -> Self {
        Self { policy }
    }

    pub fn version(&self) -> u64 {
        self.policy.version
    }

    pub fn evaluate(&self, proposal: &ActionProposal) -> PolicyDecision {
        for rule in &self.policy.rules {
            match rule {
                PolicyRule::MaxResourceCost(max) => {
                    if proposal.resource_cost > *max {
                        return PolicyDecision::Reject(format!(
                            "resource_cost {} exceeds max {}",
                            proposal.resource_cost, max
                        ));
                    }
                }
                PolicyRule::MaxRegions(max) => {
                    // Avaliado externamente; aqui apenas registra a regra.
                    let _ = max;
                }
                PolicyRule::AllowedAction(action) => {
                    if proposal.action_type != *action {
                        // Se há regras de ação permitida, a ação deve estar na lista.
                        // Verificação consolidada abaixo.
                        let _ = action;
                    }
                }
                PolicyRule::DenyAction(action) => {
                    if proposal.action_type == *action {
                        return PolicyDecision::Reject(format!("action {} is denied", action));
                    }
                }
            }
        }
        // Se há regras AllowedAction, a ação deve ser uma delas.
        let allowed: Vec<&String> = self
            .policy
            .rules
            .iter()
            .filter_map(|r| match r {
                PolicyRule::AllowedAction(a) => Some(a),
                _ => None,
            })
            .collect();
        if !allowed.is_empty() && !allowed.iter().any(|a| **a == proposal.action_type) {
            return PolicyDecision::Reject(format!(
                "action {} not in allowed list",
                proposal.action_type
            ));
        }
        PolicyDecision::Authorize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policy_authorizes_low_cost() {
        let engine = PolicyEngine::new(Policy::default_policy());
        let proposal = ActionProposal {
            proposal_id: "p1".into(),
            ecoid_id: "e1".into(),
            region_id: "r1".into(),
            action_type: "EXECUTE".into(),
            resource_cost: 100,
            tick: 1,
        };
        assert_eq!(engine.evaluate(&proposal), PolicyDecision::Authorize);
    }

    #[test]
    fn rejects_excessive_cost() {
        let engine = PolicyEngine::new(Policy::default_policy());
        let proposal = ActionProposal {
            proposal_id: "p2".into(),
            ecoid_id: "e1".into(),
            region_id: "r1".into(),
            action_type: "EXECUTE".into(),
            resource_cost: 5000,
            tick: 1,
        };
        assert!(matches!(engine.evaluate(&proposal), PolicyDecision::Reject(_)));
    }

    #[test]
    fn denied_action_is_rejected() {
        let policy = Policy::new(2).with_rule(PolicyRule::DenyAction("DELETE".into()));
        let engine = PolicyEngine::new(policy);
        let proposal = ActionProposal {
            proposal_id: "p3".into(),
            ecoid_id: "e1".into(),
            region_id: "r1".into(),
            action_type: "DELETE".into(),
            resource_cost: 0,
            tick: 1,
        };
        assert!(matches!(engine.evaluate(&proposal), PolicyDecision::Reject(_)));
    }

    #[test]
    fn allowed_list_restricts_actions() {
        let policy = Policy::new(3)
            .with_rule(PolicyRule::AllowedAction("READ".into()))
            .with_rule(PolicyRule::AllowedAction("WRITE".into()));
        let engine = PolicyEngine::new(policy);
        let ok = ActionProposal {
            proposal_id: "p4".into(),
            ecoid_id: "e1".into(),
            region_id: "r1".into(),
            action_type: "READ".into(),
            resource_cost: 0,
            tick: 1,
        };
        let bad = ActionProposal {
            proposal_id: "p5".into(),
            ecoid_id: "e1".into(),
            region_id: "r1".into(),
            action_type: "DELETE".into(),
            resource_cost: 0,
            tick: 1,
        };
        assert_eq!(engine.evaluate(&ok), PolicyDecision::Authorize);
        assert!(matches!(engine.evaluate(&bad), PolicyDecision::Reject(_)));
    }

    #[test]
    fn version_is_exposed() {
        let engine = PolicyEngine::new(Policy::new(42));
        assert_eq!(engine.version(), 42);
    }
}