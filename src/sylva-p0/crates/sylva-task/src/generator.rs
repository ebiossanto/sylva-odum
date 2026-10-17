//! Sylva P0 — Task Generator
//!
//! Deterministic task generation for simulation scenarios.

#[allow(unused_imports)]
use serde::{Deserialize, Serialize};
use sylva_domain::{RegionId, TaskId, TaskType, Tick};
use sylva_domain::rng::SylvaRng;

use crate::{Task, TaskRequirement};

#[derive(Debug, Clone, Deserialize)]
pub struct TaskGeneratorConfig {
    pub tasks_per_tick: u64,
    pub priority_range: (u64, u64),
    pub deadline_ticks: u64,
    pub reward_range: (u64, u64),
    pub quality_threshold_range: (u32, u32),
}

impl Default for TaskGeneratorConfig {
    fn default() -> Self {
        Self {
            tasks_per_tick: 2,
            priority_range: (1, 100),
            deadline_ticks: 200,
            reward_range: (100, 1000),
            quality_threshold_range: (500_000, 900_000),
        }
    }
}

pub struct TaskGenerator {
    config: TaskGeneratorConfig,
    counter: u64,
}

impl TaskGenerator {
    pub fn new(config: TaskGeneratorConfig) -> Self {
        Self { config, counter: 0 }
    }

    pub fn generate_tasks(
        &mut self,
        rng: &mut SylvaRng,
        tick: Tick,
        region_id: RegionId,
        count: usize,
    ) -> Vec<Task> {
        let mut tasks = Vec::new();
        for _ in 0..count {
            let task = self.generate_one(rng, tick, region_id.clone());
            tasks.push(task);
        }
        tasks
    }

    fn generate_one(&mut self, rng: &mut SylvaRng, tick: Tick, region_id: RegionId) -> Task {
        self.counter += 1;
        let task_id = TaskId(format!("task_{:016x}", self.counter));

        let task_type = match rng.next_u32_below(8) {
            0 => TaskType::Observe,
            1 => TaskType::Classify,
            2 => TaskType::Predict,
            3 => TaskType::Plan,
            4 => TaskType::Retrieve,
            5 => TaskType::Repair,
            6 => TaskType::Recycle,
            _ => TaskType::Defend,
        };

        let priority = rng.next_f64_range(
            self.config.priority_range.0 as f64,
            self.config.priority_range.1 as f64,
        ) as u64;

        let deadline_tick = Tick::new(tick.0 + self.config.deadline_ticks);
        let reward = rng.next_f64_range(
            self.config.reward_range.0 as f64,
            self.config.reward_range.1 as f64,
        ) as u64;

        let quality_threshold = rng.next_f64_range(
            self.config.quality_threshold_range.0 as f64,
            self.config.quality_threshold_range.1 as f64,
        ) as u32;

        let critical = rng.next_bool(0.2);

        let requirements = vec![TaskRequirement {
            capability_id: task_type.as_str().to_string(),
            minimum_quality_micro: quality_threshold,
            minimum_capacity: 1,
        }];

        Task::new(
            task_id,
            region_id,
            task_type,
            priority,
            critical,
            tick,
            deadline_tick,
            reward,
            quality_threshold,
            requirements,
            "{}",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generator_creates_tasks_deterministically() {
        let config = TaskGeneratorConfig::default();
        let mut gen1 = TaskGenerator::new(config.clone());
        let mut gen2 = TaskGenerator::new(config);

        let mut rng1 = SylvaRng::new(42);
        let mut rng2 = SylvaRng::new(42);

        let tasks1 = gen1.generate_tasks(&mut rng1, Tick::new(100), RegionId("r1".into()), 5);
        let tasks2 = gen2.generate_tasks(&mut rng2, Tick::new(100), RegionId("r1".into()), 5);

        assert_eq!(tasks1.len(), 5);
        assert_eq!(tasks2.len(), 5);
        for (t1, t2) in tasks1.iter().zip(tasks2.iter()) {
            assert_eq!(t1.task_id.0, t2.task_id.0);
            assert_eq!(t1.task_type, t2.task_type);
            assert_eq!(t1.priority, t2.priority);
        }
    }

    #[test]
    fn generated_task_has_valid_deadline() {
        let config = TaskGeneratorConfig::default();
        let mut gen = TaskGenerator::new(config);
        let mut rng = SylvaRng::new(99);
        let tasks = gen.generate_tasks(&mut rng, Tick::new(100), RegionId("r1".into()), 1);
        assert_eq!(tasks[0].deadline_tick, Tick::new(300));
    }

    #[test]
    fn generated_task_has_requirements() {
        let config = TaskGeneratorConfig::default();
        let mut gen = TaskGenerator::new(config);
        let mut rng = SylvaRng::new(7);
        let tasks = gen.generate_tasks(&mut rng, Tick::new(0), RegionId("r1".into()), 1);
        assert!(!tasks[0].requirements.is_empty());
    }
}
