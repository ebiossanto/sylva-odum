//! Sylva P0 — Runtime
//!
//! Deterministic tick-based execution loop.

use serde::{Deserialize, Serialize};
use sylva_domain::{DomainError, Tick, WorldId, WorldState};
use sylva_world::World;


/// Configuration for a simulation run.
#[derive(Debug, Clone, Deserialize)]
pub struct RuntimeConfig {
    pub world_id: WorldId,
    pub seed: u64,
    pub max_ticks: u64,
    pub snapshot_interval: Option<u64>,
}

impl RuntimeConfig {
    pub fn new(world_id: WorldId, seed: u64, max_ticks: u64) -> Self {
        Self {
            world_id,
            seed,
            max_ticks,
            snapshot_interval: Some(100),
        }
    }
}

/// Result of a simulation run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunResult {
    pub world_id: WorldId,
    pub final_tick: Tick,
    pub final_state: WorldState,
    pub total_events: u64,
    pub snapshots: Vec<Tick>,
}

/// The simulation runtime.
pub struct Runtime {
    config: RuntimeConfig,
    world: World,
    current_tick: Tick,
    total_events: u64,
    snapshots: Vec<Tick>,
    gateway: sylva_gateway::EffectGateway,
}

impl Runtime {
    /// Create a new runtime with a world.
    pub fn new(config: RuntimeConfig, world: World) -> Self {
        Self {
            config,
            world,
            current_tick: Tick::new(0),
            total_events: 0,
            snapshots: Vec::new(),
            gateway: sylva_gateway::EffectGateway::new(
                sylva_policy::PolicyEngine::new(sylva_policy::Policy::default_policy()),
                sylva_invariant::default_checker(),
            ),
        }
    }

    /// Get current tick.
    pub fn current_tick(&self) -> Tick {
        self.current_tick
    }

    /// Get reference to world.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Get mutable reference to world.
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Get reference to the effect gateway.
    pub fn gateway(&self) -> &sylva_gateway::EffectGateway {
        &self.gateway
    }

    /// Get mutable reference to the effect gateway.
    pub fn gateway_mut(&mut self) -> &mut sylva_gateway::EffectGateway {
        &mut self.gateway
    }

    /// Apply an action through the gateway (no state change without authorization).
    pub fn apply_action(
        &mut self,
        proposal: &sylva_policy::ActionProposal,
    ) -> sylva_gateway::GatewayDecision {
        self.gateway.authorize(proposal, &self.world, self.current_tick)
    }

    /// Advance one tick.
    pub fn step(&mut self) -> Result<bool, DomainError> {
        if self.world.state != WorldState::Running {
            return Err(DomainError::InvalidStateTransition {
                from: self.world.state.as_str().to_string(),
                to: "RUNNING".into(),
            });
        }

        // Advance tick
        self.current_tick = self.current_tick.next();
        self.total_events += 1;

        // Sync mycelium (anti-entropia) and collect metrics.
        self.world.sync_mycelium();
        self.world.collect_metrics();

        // Take snapshot if needed
        if let Some(interval) = self.config.snapshot_interval {
            if self.current_tick.0 % interval == 0 {
                self.snapshots.push(self.current_tick);
            }
        }

        // Check if we've reached max ticks
        if self.current_tick.0 >= self.config.max_ticks {
            self.world.state = WorldState::Completed;
            return Ok(false);
        }

        Ok(true)
    }

    /// Run the simulation to completion.
    pub fn run(&mut self) -> Result<RunResult, DomainError> {
        self.world.start()?;

        loop {
            let continuing = self.step()?;
            if !continuing { break; }
        }

        Ok(RunResult {
            world_id: self.config.world_id.clone(),
            final_tick: self.current_tick,
            final_state: self.world.state.clone(),
            total_events: self.total_events,
            snapshots: self.snapshots.clone(),
        })
    }

    /// Run for a specific number of ticks.
    pub fn run_for(&mut self, ticks: u64) -> Result<RunResult, DomainError> {
        self.world.start()?;

        for _ in 0..ticks {
            if self.current_tick.0 >= self.config.max_ticks { break; }
            let continuing = self.step()?;
            if !continuing { break; }
        }

        Ok(RunResult {
            world_id: self.config.world_id.clone(),
            final_tick: self.current_tick,
            final_state: self.world.state.clone(),
            total_events: self.total_events,
            snapshots: self.snapshots.clone(),
        })
    }

    /// Pause the simulation.
    pub fn pause(&mut self) -> Result<(), DomainError> {
        self.world.pause()
    }

    /// Resume the simulation.
    pub fn resume(&mut self) -> Result<(), DomainError> {
        self.world.start()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sylva_domain::{RegionId, WorldId};
    use sylva_soil::{SoilProfile, SoilType};
    use sylva_domain::MicroRatio;
    #[allow(unused_imports)]
    use sylva_world::{Location, Region, RegionType};

    fn create_test_world() -> World {
        let mut world = World::new(WorldId("world_test".into()), "test", 1001, "{}");
        world.add_soil(SoilProfile::new(
            "soil_rich", SoilType::Rich, 1_000_000, 1_000_000, 1_000_000, 1_000_000,
            MicroRatio::new(999_000).unwrap(),
        ).unwrap()).unwrap();
        world.add_region(sylva_world::Region::new(
            RegionId("region_1".into()), "test_region", sylva_world::RegionType::Sensory,
        )).unwrap();
        world.add_location(sylva_world::Location::new(
            sylva_domain::LocationId("loc_1".into()),
            RegionId("region_1".into()),
            "soil_rich",
            "test_loc",
        )).unwrap();
        world
    }

    #[test]
    fn runtime_creation() {
        let config = RuntimeConfig::new(WorldId("w1".into()), 1001, 100);
        let world = create_test_world();
        let runtime = Runtime::new(config, world);
        assert_eq!(runtime.current_tick(), Tick::new(0));
    }

    #[test]
    fn step_advances_tick() {
        let config = RuntimeConfig::new(WorldId("w1".into()), 1001, 100);
        let world = create_test_world();
        let mut runtime = Runtime::new(config, world);
        runtime.world.start().unwrap();
        let continuing = runtime.step().unwrap();
        assert!(continuing);
        assert_eq!(runtime.current_tick(), Tick::new(1));
    }

    #[test]
    fn run_completes() {
        let config = RuntimeConfig::new(WorldId("w1".into()), 1001, 10);
        let world = create_test_world();
        let mut runtime = Runtime::new(config, world);
        let result = runtime.run().unwrap();
        assert_eq!(result.final_tick, Tick::new(10));
        assert_eq!(result.final_state, WorldState::Completed);
    }

    #[test]
    fn run_for_specific_ticks() {
        let config = RuntimeConfig::new(WorldId("w1".into()), 1001, 100);
        let world = create_test_world();
        let mut runtime = Runtime::new(config, world);
        let result = runtime.run_for(5).unwrap();
        assert_eq!(result.final_tick, Tick::new(5));
    }

    #[test]
    fn pause_and_resume() {
        let config = RuntimeConfig::new(WorldId("w1".into()), 1001, 100);
        let world = create_test_world();
        let mut runtime = Runtime::new(config, world);
        runtime.run_for(3).unwrap();
        runtime.pause().unwrap();
        assert_eq!(runtime.world().state, WorldState::Paused);
        runtime.resume().unwrap();
        assert_eq!(runtime.world().state, WorldState::Running);
    }

    #[test]
    fn step_fails_when_not_running() {
        let config = RuntimeConfig::new(WorldId("w1".into()), 1001, 100);
        let world = create_test_world();
        let mut runtime = Runtime::new(config, world);
        assert!(runtime.step().is_err());
    }
}
