//! Sylva P0 — Domain Types
//!
//! Fundamental types: IDs, enums, errors, hashing, canonical serialization.

pub mod rng;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;

// ─── IDs Tipados ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorldId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RegionId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LocationId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EcoidId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LineageId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LeafId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TaskId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WasteId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProposalId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EffectId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EventId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SeedId(pub String);

impl fmt::Display for WorldId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.0) }
}
impl fmt::Display for EcoidId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.0) }
}
impl fmt::Display for RegionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.0) }
}

// ─── Clock ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Tick(pub u64);

impl Tick {
    pub fn new(v: u64) -> Self { Self(v) }
    pub fn next(self) -> Self { Self(self.0 + 1) }
}

impl fmt::Display for Tick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.0) }
}

// ─── Resource Units ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ResourceUnits(pub u64);

impl ResourceUnits {
    pub const ZERO: Self = Self(0);
    pub fn new(v: u64) -> Self { Self(v) }
    pub fn is_zero(self) -> bool { self.0 == 0 }
    pub fn saturating_sub(self, other: Self) -> Self { Self(self.0.saturating_sub(other.0)) }
    pub fn saturating_add(self, other: Self) -> Self { Self(self.0.saturating_add(other.0)) }
}

impl fmt::Display for ResourceUnits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.0) }
}

// ─── MicroRatio (0..1_000_000) ──────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicroRatio(pub u32);

impl MicroRatio {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1_000_000);

    pub fn new(v: u32) -> Result<Self, DomainError> {
        if v > 1_000_000 {
            Err(DomainError::InvalidRatio(v))
        } else {
            Ok(Self(v))
        }
    }

    pub fn from_parts(num: u64, den: u64) -> Result<Self, DomainError> {
        if den == 0 { return Err(DomainError::DivisionByZero); }
        let v = ((num * 1_000_000) / den) as u32;
        Ok(Self(v.min(1_000_000)))
    }

    pub fn as_f64(self) -> f64 { self.0 as f64 / 1_000_000.0 }
}

// ─── Enums de Domínio ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpeciesType {
    Producer,
    Consumer,
    Decomposer,
    Mutualist,
    Defender,
    Pioneer,
}

impl SpeciesType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Producer => "PRODUCER",
            Self::Consumer => "CONSUMER",
            Self::Decomposer => "DECOMPOSER",
            Self::Mutualist => "MUTUALIST",
            Self::Defender => "DEFENDER",
            Self::Pioneer => "PIONEER",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifecycleState {
    Seed,
    Germinating,
    Active,
    Stressed,
    Dormant,
    Degraded,
    Quarantined,
    Decomposing,
    Dead,
}

impl LifecycleState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Seed => "SEED",
            Self::Germinating => "GERMINATING",
            Self::Active => "ACTIVE",
            Self::Stressed => "STRESSED",
            Self::Dormant => "DORMANT",
            Self::Degraded => "DEGRADED",
            Self::Quarantined => "QUARANTINED",
            Self::Decomposing => "DECOMPOSING",
            Self::Dead => "DEAD",
        }
    }

    pub fn is_terminal(self) -> bool { matches!(self, Self::Dead) }
    pub fn can_act(self) -> bool {
        matches!(self, Self::Active | Self::Stressed)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SuccessionState {
    Bare,
    Colonizing,
    Pioneer,
    Developing,
    Mature,
    Stressed,
    Degraded,
    Recovering,
}

impl SuccessionState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bare => "BARE",
            Self::Colonizing => "COLONIZING",
            Self::Pioneer => "PIONEER",
            Self::Developing => "DEVELOPING",
            Self::Mature => "MATURE",
            Self::Stressed => "STRESSED",
            Self::Degraded => "DEGRADED",
            Self::Recovering => "RECOVERING",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldState {
    Created,
    Running,
    Paused,
    Completed,
    Failed,
}

impl WorldState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "CREATED",
            Self::Running => "RUNNING",
            Self::Paused => "PAUSED",
            Self::Completed => "COMPLETED",
            Self::Failed => "FAILED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResourceType {
    Energy,
    Compute,
    Memory,
    Bandwidth,
    Knowledge,
}

impl ResourceType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Energy => "ENERGY",
            Self::Compute => "COMPUTE",
            Self::Memory => "MEMORY",
            Self::Bandwidth => "BANDWIDTH",
            Self::Knowledge => "KNOWLEDGE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskType {
    Observe,
    Classify,
    Predict,
    Plan,
    Retrieve,
    Repair,
    Recycle,
    Defend,
}

impl TaskType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Observe => "OBSERVE",
            Self::Classify => "CLASSIFY",
            Self::Predict => "PREDICT",
            Self::Plan => "PLAN",
            Self::Retrieve => "RETRIEVE",
            Self::Repair => "REPAIR",
            Self::Recycle => "RECYCLE",
            Self::Defend => "DEFEND",
        }
    }
}

// ─── Erros de Domínio ────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum DomainError {
    #[error("resource value cannot be negative")]
    NegativeResource,
    #[error("invalid ratio: {0} (must be 0..=1000000)")]
    InvalidRatio(u32),
    #[error("division by zero")]
    DivisionByZero,
    #[error("invalid state transition: {from} -> {to}")]
    InvalidStateTransition { from: String, to: String },
    #[error("resource conservation violated: available={available}, reserved={reserved}, allocated={allocated}, waste={waste}, capacity={capacity}")]
    ConservationViolated { available: u64, reserved: u64, allocated: u64, waste: u64, capacity: u64 },
    #[error("type confusion: expected {expected}, got {got}")]
    TypeConfusion { expected: String, got: String },
    #[error("version conflict: expected {expected}, found {found}")]
    VersionConflict { expected: u64, found: u64 },
    #[error("invalid configuration: {0}")]
    InvalidConfiguration(String),
}

// ─── Hashing Canônico ────────────────────────────────────────────────────────

pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

pub fn canonical_json<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
    serde_json::to_string(value)
}

// ─── Eventos de Domínio ─────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventIdTyped(pub String);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainEvent {
    pub event_id: EventIdTyped,
    pub tick: Tick,
    pub event_type: String,
    pub source_type: String,
    pub source_id: String,
    pub region_id: Option<RegionId>,
    pub correlation_id: Option<String>,
    pub causation_id: Option<String>,
    pub payload_json: String,
    pub payload_digest: String,
    pub previous_event_digest: Option<String>,
    pub event_digest: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_next() {
        assert_eq!(Tick::new(0).next(), Tick::new(1));
    }

    #[test]
    fn resource_units_no_negative() {
        let a = ResourceUnits::new(5);
        let b = ResourceUnits::new(3);
        assert_eq!(a.saturating_sub(b), ResourceUnits::new(2));
        assert_eq!(b.saturating_sub(a), ResourceUnits::ZERO);
    }

    #[test]
    fn micro_ratio_range() {
        assert!(MicroRatio::new(0).is_ok());
        assert!(MicroRatio::new(1_000_000).is_ok());
        assert!(MicroRatio::new(1_000_001).is_err());
    }

    #[test]
    fn lifecycle_can_act() {
        assert!(LifecycleState::Active.can_act());
        assert!(LifecycleState::Stressed.can_act());
        assert!(!LifecycleState::Dead.can_act());
        assert!(!LifecycleState::Dormant.can_act());
    }

    #[test]
    fn species_as_str() {
        assert_eq!(SpeciesType::Producer.as_str(), "PRODUCER");
        assert_eq!(SpeciesType::Pioneer.as_str(), "PIONEER");
    }

    #[test]
    fn canonical_json_deterministic() {
        let v = serde_json::json!({"b": 2, "a": 1});
        let s = canonical_json(&v).unwrap();
        assert!(s.contains("\"a\":1"));
    }

    #[test]
    fn sha256_deterministic() {
        let h1 = sha256_hex(b"hello");
        let h2 = sha256_hex(b"hello");
        assert_eq!(h1, h2);
    }
}
