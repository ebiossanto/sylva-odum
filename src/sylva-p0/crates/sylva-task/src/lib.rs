//! Sylva P0 — Tasks & Functional Chains
//!
//! Task lifecycle, assignments, contributions, and fruits.

pub mod generator;

use serde::{Deserialize, Serialize};
use sylva_domain::{DomainError, RegionId, TaskId, TaskType, Tick};
#[allow(unused_imports)]
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskState {
    Created,
    Announced,
    Assigned,
    Running,
    Validating,
    Completed,
    Failed,
    Expired,
    Cancelled,
}

impl TaskState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "CREATED",
            Self::Announced => "ANNOUNCED",
            Self::Assigned => "ASSIGNED",
            Self::Running => "RUNNING",
            Self::Validating => "VALIDATING",
            Self::Completed => "COMPLETED",
            Self::Failed => "FAILED",
            Self::Expired => "EXPIRED",
            Self::Cancelled => "CANCELLED",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContributionType {
    Observe,
    Classify,
    Predict,
    Plan,
    Retrieve,
    Repair,
    Recycle,
    Defend,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRequirement {
    pub capability_id: String,
    pub minimum_quality_micro: u32,
    pub minimum_capacity: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub task_id: TaskId,
    pub origin_region_id: RegionId,
    pub task_type: TaskType,
    pub priority: u64,
    pub critical: bool,
    pub state: TaskState,
    pub created_tick: Tick,
    pub deadline_tick: Tick,
    pub completed_tick: Option<Tick>,
    pub reward: u64,
    pub quality_threshold_micro: u32,
    pub requirements: Vec<TaskRequirement>,
    pub input_json: String,
    pub result_json: Option<String>,
}

impl Task {
    pub fn new(
        task_id: TaskId,
        origin_region_id: RegionId,
        task_type: TaskType,
        priority: u64,
        critical: bool,
        created_tick: Tick,
        deadline_tick: Tick,
        reward: u64,
        quality_threshold_micro: u32,
        requirements: Vec<TaskRequirement>,
        input_json: impl Into<String>,
    ) -> Self {
        Self {
            task_id,
            origin_region_id,
            task_type,
            priority,
            critical,
            state: TaskState::Created,
            created_tick,
            deadline_tick,
            completed_tick: None,
            reward,
            quality_threshold_micro,
            requirements,
            input_json: input_json.into(),
            result_json: None,
        }
    }

    pub fn is_expired(&self, current_tick: Tick) -> bool {
        current_tick.0 > self.deadline_tick.0
    }

    pub fn is_completed(&self) -> bool {
        self.state == TaskState::Completed
    }

    pub fn can_assign(&self) -> bool {
        matches!(self.state, TaskState::Announced | TaskState::Created)
    }

    pub fn transition_to(&mut self, new_state: TaskState) -> Result<(), DomainError> {
        if !self.is_valid_transition(new_state) {
            return Err(DomainError::InvalidStateTransition {
                from: self.state.as_str().to_string(),
                to: new_state.as_str().to_string(),
            });
        }
        if new_state == TaskState::Completed {
            self.completed_tick = Some(self.created_tick);
        }
        self.state = new_state;
        Ok(())
    }

    fn is_valid_transition(&self, new_state: TaskState) -> bool {
        use TaskState::*;
        match (self.state, new_state) {
            (Created, Announced) => true,
            (Created, Cancelled) => true,
            (Created, Expired) => true,
            (Announced, Assigned) => true,
            (Announced, Expired) => true,
            (Announced, Cancelled) => true,
            (Assigned, Running) => true,
            (Assigned, Failed) => true,
            (Assigned, Expired) => true,
            (Running, Validating) => true,
            (Running, Failed) => true,
            (Running, Expired) => true,
            (Validating, Completed) => true,
            (Validating, Failed) => true,
            (Completed, _) => false,
            (Failed, _) => false,
            (Expired, _) => false,
            (Cancelled, _) => false,
            _ => false,
        }
    }

    pub fn check_deadline(&mut self, current_tick: Tick) -> Result<bool, DomainError> {
        if self.is_expired(current_tick) && !matches!(self.state, TaskState::Completed | TaskState::Failed | TaskState::Expired | TaskState::Cancelled) {
            self.transition_to(TaskState::Expired)?;
            return Ok(true);
        }
        Ok(false)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssignmentState {
    Proposed,
    Accepted,
    Active,
    Released,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskAssignment {
    pub assignment_id: String,
    pub task_id: TaskId,
    pub ecoid_id: sylva_domain::EcoidId,
    pub role: String,
    pub assigned_tick: Tick,
    pub released_tick: Option<Tick>,
    pub state: AssignmentState,
}

impl TaskAssignment {
    pub fn new(
        assignment_id: impl Into<String>,
        task_id: TaskId,
        ecoid_id: sylva_domain::EcoidId,
        role: impl Into<String>,
        assigned_tick: Tick,
    ) -> Self {
        Self {
            assignment_id: assignment_id.into(),
            task_id,
            ecoid_id,
            role: role.into(),
            assigned_tick,
            released_tick: None,
            state: AssignmentState::Proposed,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskContribution {
    pub contribution_id: String,
    pub task_id: TaskId,
    pub ecoid_id: sylva_domain::EcoidId,
    pub tick: Tick,
    pub contribution_type: ContributionType,
    pub quality_micro: u32,
    pub resource_cost_json: String,
    pub payload_ref: Option<String>,
    pub digest: String,
}

impl TaskContribution {
    pub fn new(
        contribution_id: impl Into<String>,
        task_id: TaskId,
        ecoid_id: sylva_domain::EcoidId,
        tick: Tick,
        contribution_type: ContributionType,
        quality_micro: u32,
        resource_cost_json: impl Into<String>,
        digest: impl Into<String>,
    ) -> Self {
        Self {
            contribution_id: contribution_id.into(),
            task_id,
            ecoid_id,
            tick,
            contribution_type,
            quality_micro,
            resource_cost_json: resource_cost_json.into(),
            payload_ref: None,
            digest: digest.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fruit {
    pub fruit_id: String,
    pub task_id: TaskId,
    pub producer_lineage_json: String,
    pub result_json: String,
    pub quality_micro: u32,
    pub validation_json: String,
    pub environment_snapshot_id: Option<String>,
    pub created_tick: Tick,
    pub digest: String,
}

impl Fruit {
    pub fn new(
        fruit_id: impl Into<String>,
        task_id: TaskId,
        producer_lineage_json: impl Into<String>,
        result_json: impl Into<String>,
        quality_micro: u32,
        validation_json: impl Into<String>,
        created_tick: Tick,
        digest: impl Into<String>,
    ) -> Self {
        Self {
            fruit_id: fruit_id.into(),
            task_id,
            producer_lineage_json: producer_lineage_json.into(),
            result_json: result_json.into(),
            quality_micro,
            validation_json: validation_json.into(),
            environment_snapshot_id: None,
            created_tick,
            digest: digest.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskChain {
    pub task_id: TaskId,
    pub contributions: Vec<TaskContribution>,
    pub fruits: Vec<Fruit>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_task() -> Task {
        Task::new(
            TaskId("task_01".into()),
            RegionId("region_sensory".into()),
            TaskType::Classify,
            80,
            true,
            Tick::new(100),
            Tick::new(500),
            1000,
            850_000,
            vec![TaskRequirement {
                capability_id: "CLASSIFY".into(),
                minimum_quality_micro: 850_000,
                minimum_capacity: 1,
            }],
            "{}",
        )
    }

    #[test]
    fn task_creation() {
        let task = create_test_task();
        assert_eq!(task.state, TaskState::Created);
        assert_eq!(task.priority, 80);
        assert!(task.critical);
    }

    #[test]
    fn task_lifecycle_to_completed() {
        let mut task = create_test_task();
        task.transition_to(TaskState::Announced).unwrap();
        task.transition_to(TaskState::Assigned).unwrap();
        task.transition_to(TaskState::Running).unwrap();
        task.transition_to(TaskState::Validating).unwrap();
        task.transition_to(TaskState::Completed).unwrap();
        assert!(task.is_completed());
        assert!(task.completed_tick.is_some());
    }

    #[test]
    fn task_invalid_transition_fails() {
        let mut task = create_test_task();
        assert!(task.transition_to(TaskState::Completed).is_err());
        assert!(task.transition_to(TaskState::Running).is_err());
    }

    #[test]
    fn task_expiration() {
        let mut task = create_test_task();
        let expired = task.check_deadline(Tick::new(600)).unwrap();
        assert!(expired);
        assert_eq!(task.state, TaskState::Expired);
    }

    #[test]
    fn task_not_expired_before_deadline() {
        let mut task = create_test_task();
        let expired = task.check_deadline(Tick::new(400)).unwrap();
        assert!(!expired);
        assert_eq!(task.state, TaskState::Created);
    }

    #[test]
    fn task_cancel_from_created() {
        let mut task = create_test_task();
        task.transition_to(TaskState::Cancelled).unwrap();
        assert_eq!(task.state, TaskState::Cancelled);
    }

    #[test]
    fn task_fail_from_running() {
        let mut task = create_test_task();
        task.transition_to(TaskState::Announced).unwrap();
        task.transition_to(TaskState::Assigned).unwrap();
        task.transition_to(TaskState::Running).unwrap();
        task.transition_to(TaskState::Failed).unwrap();
        assert_eq!(task.state, TaskState::Failed);
    }

    #[test]
    fn contribution_creation() {
        let c = TaskContribution::new(
            "contrib_01",
            TaskId("task_01".into()),
            sylva_domain::EcoidId("ecoid_01".into()),
            Tick::new(150),
            ContributionType::Classify,
            900_000,
            "{}",
            "digest_01",
        );
        assert_eq!(c.quality_micro, 900_000);
    }

    #[test]
    fn fruit_creation() {
        let f = Fruit::new(
            "fruit_01",
            TaskId("task_01".into()),
            "{}",
            "{}",
            920_000,
            "{}",
            Tick::new(200),
            "digest_fruit_01",
        );
        assert_eq!(f.quality_micro, 920_000);
    }

    #[test]
    fn assignment_creation() {
        let a = TaskAssignment::new(
            "assign_01",
            TaskId("task_01".into()),
            sylva_domain::EcoidId("ecoid_01".into()),
            "worker",
            Tick::new(120),
        );
        assert_eq!(a.state, AssignmentState::Proposed);
    }
}
