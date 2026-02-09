//! Activity IR (Intermediate Representation) domain types.
//!
//! The IR is the deterministic artifact produced by all three designer
//! interfaces (Wizard, Visual Editor, DSL). The scoring engine and
//! state machine execute only the IR — never raw UI objects.

use serde::{Deserialize, Serialize};

use crate::activity::{
    ActivityType, DataSourceConfig, Locality, Openness, RoleDefinition, TimeConstraint,
};

/// Current schema version for the Activity IR format.
pub const IR_SCHEMA_VERSION: u32 = 1;

/// Maximum number of bytecode instructions allowed in a scoring program.
pub const IR_MAX_INSTRUCTIONS: usize = 10_000;

/// The complete Activity IR — a deterministic, serializable, versionable artifact.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActivityIR {
    /// Schema version for forward/backward compatibility.
    pub schema_version: u32,
    /// Structural definition.
    pub structure: IRStructure,
    /// Compiled scoring bytecode.
    pub scoring_bytecode: ScoringBytecode,
    /// State transition rules.
    pub state_rules: Vec<StateRule>,
    /// Validation rules (geofence checks, source acceptance, etc.).
    pub validation_rules: Vec<ValidationRule>,
    /// Optional map/route geometry for route-accuracy evaluation.
    pub route_geometry: Option<serde_json::Value>,
}

/// Structural definition within the IR.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IRStructure {
    pub activity_type: ActivityType,
    pub openness: Openness,
    pub locality: Locality,
    pub time_constraint: TimeConstraint,
    pub roles: Vec<RoleDefinition>,
    pub data_sources: Vec<DataSourceConfig>,
}

/// Compiled scoring bytecode — a stack-machine program.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScoringBytecode {
    pub instructions: Vec<Instruction>,
}

/// A single bytecode instruction for the scoring stack machine.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Instruction {
    /// Push a constant value onto the stack.
    PushConst {
        value: f64,
    },
    /// Push a named variable's value onto the stack.
    PushVar {
        name: String,
    },
    /// Arithmetic: pop two values, push result.
    Add,
    Sub,
    Mul,
    Div,
    /// Comparison: pop two values, push boolean (1.0 or 0.0).
    Gt,
    Lt,
    Eq,
    /// Filter events by a named condition.
    FilterEvents {
        condition: String,
    },
    /// Aggregate: sum all values on the stack segment.
    AggregateSum,
    /// Aggregate: average all values on the stack segment.
    AggregateAvg,
    /// Aggregate: count of items in stack segment.
    AggregateCount,
    /// Return the top of stack as the final result.
    Return,
}

/// A rule governing activity state transitions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StateRule {
    pub from_state: String,
    pub to_state: String,
    pub condition: Option<String>,
}

/// A validation rule applied during activity execution.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ValidationRule {
    pub rule_type: ValidationType,
    pub params: serde_json::Value,
}

/// Types of validation rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationType {
    GeofenceCheck,
    SourceAcceptance,
    OracleSchema,
    TimeWindow,
    ParticipantLimit,
}
