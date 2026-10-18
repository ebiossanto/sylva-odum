//! Sylva P0 — Gateway de efeitos (Fase 4).
//!
//! Fronteira constitucional: nenhuma alteração do mundo ocorre sem passar
//! por `EffectGateway`, que verifica política, invariantes, reserva recursos
//! atomicamente e emite recibos.

use serde::{Deserialize, Serialize};
use sylva_domain::Tick;
use sylva_invariant::InvariantChecker;
use sylva_policy::{ActionProposal, PolicyDecision, PolicyEngine};
use sylva_world::World;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Obligation {
    pub description: String,
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectReceipt {
    pub proposal_id: String,
    pub authorized: bool,
    pub tick: u64,
    pub effects_applied: u64,
    pub obligations: Vec<Obligation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GatewayDecision {
    Authorized(EffectReceipt),
    Rejected(String),
}

pub struct EffectGateway {
    pub policy_engine: PolicyEngine,
    pub invariant_checker: InvariantChecker,
    pub reserved_resources: u64,
}

impl EffectGateway {
    pub fn new(policy_engine: PolicyEngine, invariant_checker: InvariantChecker) -> Self {
        Self {
            policy_engine,
            invariant_checker,
            reserved_resources: 0,
        }
    }

    /// Autoriza ou rejeita uma proposta. Verifica política e invariantes;
    /// reserva recursos atomicamente e emite recibo se autorizada.
    pub fn authorize(
        &mut self,
        proposal: &ActionProposal,
        world: &World,
        current_tick: Tick,
    ) -> GatewayDecision {
        // 1. Política.
        match self.policy_engine.evaluate(proposal) {
            PolicyDecision::Reject(reason) => {
                return GatewayDecision::Rejected(format!("policy: {}", reason));
            }
            PolicyDecision::Authorize => {}
        }
        // 2. Invariantes.
        let violations = self.invariant_checker.check_all(world);
        if !violations.is_empty() {
            return GatewayDecision::Rejected(format!(
                "invariant: {}",
                violations[0].message
            ));
        }
        // 3. Reserva atômica de recursos.
        self.reserved_resources += proposal.resource_cost;
        // 4. Recibo de efeito.
        let receipt = EffectReceipt {
            proposal_id: proposal.proposal_id.clone(),
            authorized: true,
            tick: current_tick.0,
            effects_applied: 1,
            obligations: Vec::new(),
        };
        GatewayDecision::Authorized(receipt)
    }

    /// Recuperação conservadora: libera reservas em caso de falha.
    pub fn recover_conservative(&mut self) {
        self.reserved_resources = 0;
    }

    pub fn reserved_resources(&self) -> u64 {
        self.reserved_resources
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sylva_invariant::default_checker;
    use sylva_policy::{Policy, PolicyEngine};
    use sylva_world::World;

    fn make_world() -> World {
        let mut w = World::new(sylva_domain::WorldId("w".into()), "test", 1, "{}");
        let r = sylva_world::Region::new(
            sylva_domain::RegionId("r1".into()),
            "region1",
            sylva_world::RegionType::Cognitive,
        );
        w.add_region(r).unwrap();
        w
    }

    fn make_gateway() -> EffectGateway {
        EffectGateway::new(
            PolicyEngine::new(Policy::default_policy()),
            default_checker(),
        )
    }

    #[test]
    fn authorizes_valid_proposal() {
        let mut gw = make_gateway();
        let w = make_world();
        let proposal = ActionProposal {
            proposal_id: "p1".into(),
            ecoid_id: "e1".into(),
            region_id: "r1".into(),
            action_type: "EXECUTE".into(),
            resource_cost: 100,
            tick: 1,
        };
        let decision = gw.authorize(&proposal, &w, sylva_domain::Tick::new(1));
        assert!(matches!(decision, GatewayDecision::Authorized(_)));
        assert_eq!(gw.reserved_resources(), 100);
    }

    #[test]
    fn rejects_policy_violation() {
        let mut gw = make_gateway();
        let w = make_world();
        let proposal = ActionProposal {
            proposal_id: "p2".into(),
            ecoid_id: "e1".into(),
            region_id: "r1".into(),
            action_type: "EXECUTE".into(),
            resource_cost: 5000,
            tick: 1,
        };
        let decision = gw.authorize(&proposal, &w, sylva_domain::Tick::new(1));
        assert!(matches!(decision, GatewayDecision::Rejected(_)));
        assert_eq!(gw.reserved_resources(), 0);
    }

    #[test]
    fn rejects_invariant_violation() {
        let mut gw = make_gateway();
        let w = World::new(sylva_domain::WorldId("w".into()), "test", 1, "{}");
        // Mundo vazio viola MIN_REGIONS.
        let proposal = ActionProposal {
            proposal_id: "p3".into(),
            ecoid_id: "e1".into(),
            region_id: "r1".into(),
            action_type: "EXECUTE".into(),
            resource_cost: 0,
            tick: 1,
        };
        let decision = gw.authorize(&proposal, &w, sylva_domain::Tick::new(1));
        assert!(matches!(decision, GatewayDecision::Rejected(_)));
    }

    #[test]
    fn receipt_contains_proposal_id_and_tick() {
        let mut gw = make_gateway();
        let w = make_world();
        let proposal = ActionProposal {
            proposal_id: "prop-42".into(),
            ecoid_id: "e1".into(),
            region_id: "r1".into(),
            action_type: "EXECUTE".into(),
            resource_cost: 10,
            tick: 1,
        };
        if let GatewayDecision::Authorized(receipt) = gw.authorize(&proposal, &w, sylva_domain::Tick::new(7)) {
            assert_eq!(receipt.proposal_id, "prop-42");
            assert_eq!(receipt.tick, 7);
            assert!(receipt.authorized);
            assert_eq!(receipt.effects_applied, 1);
        } else {
            panic!("expected authorized");
        }
    }

    #[test]
    fn conservative_recovery_resets_reservations() {
        let mut gw = make_gateway();
        let w = make_world();
        let proposal = ActionProposal {
            proposal_id: "p4".into(),
            ecoid_id: "e1".into(),
            region_id: "r1".into(),
            action_type: "EXECUTE".into(),
            resource_cost: 50,
            tick: 1,
        };
        gw.authorize(&proposal, &w, sylva_domain::Tick::new(1));
        assert_eq!(gw.reserved_resources(), 50);
        gw.recover_conservative();
        assert_eq!(gw.reserved_resources(), 0);
    }

    #[test]
    fn multiple_authorizations_accumulate_reservations() {
        let mut gw = make_gateway();
        let w = make_world();
        for i in 0..3 {
            let proposal = ActionProposal {
                proposal_id: format!("p{}", i),
                ecoid_id: "e1".into(),
                region_id: "r1".into(),
                action_type: "EXECUTE".into(),
                resource_cost: 10,
                tick: 1,
            };
            gw.authorize(&proposal, &w, sylva_domain::Tick::new(1));
        }
        assert_eq!(gw.reserved_resources(), 30);
    }
}