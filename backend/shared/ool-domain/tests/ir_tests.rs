//! Tests for Activity IR serialization and basic structure.

use ool_domain::ir::*;
use ool_domain::activity::*;

fn sample_ir() -> ActivityIR {
    ActivityIR {
        schema_version: IR_SCHEMA_VERSION,
        structure: IRStructure {
            activity_type: ActivityType::Individual,
            openness: Openness::Open,
            locality: Locality::Global,
            time_constraint: TimeConstraint::Unbounded,
            roles: vec![],
            data_sources: vec![],
        },
        scoring_bytecode: ScoringBytecode {
            instructions: vec![
                Instruction::PushConst { value: 42.0 },
                Instruction::Return,
            ],
        },
        state_rules: vec![],
        validation_rules: vec![],
        route_geometry: None,
    }
}

#[test]
fn test_ir_serializes_and_deserializes_identically() {
    let ir = sample_ir();
    let json = serde_json::to_string(&ir).unwrap();
    let deserialized: ActivityIR = serde_json::from_str(&json).unwrap();
    assert_eq!(ir, deserialized);
}

#[test]
fn test_ir_has_correct_schema_version() {
    let ir = sample_ir();
    assert_eq!(ir.schema_version, IR_SCHEMA_VERSION);
    assert_eq!(ir.schema_version, 1);
}

#[test]
fn test_ir_max_instructions_constant() {
    assert_eq!(IR_MAX_INSTRUCTIONS, 10_000);
}

#[test]
fn test_ir_with_all_instruction_types_serializes() {
    let ir = ActivityIR {
        schema_version: IR_SCHEMA_VERSION,
        structure: IRStructure {
            activity_type: ActivityType::Group,
            openness: Openness::Limited,
            locality: Locality::Local,
            time_constraint: TimeConstraint::Bounded {
                start: chrono::Utc::now(),
                end: chrono::Utc::now(),
            },
            roles: vec![RoleDefinition {
                name: "athlete".into(),
                is_oracle: false,
                min_count: Some(1),
                max_count: Some(50),
            }],
            data_sources: vec![],
        },
        scoring_bytecode: ScoringBytecode {
            instructions: vec![
                Instruction::PushConst { value: 10.0 },
                Instruction::PushVar { name: "distance".into() },
                Instruction::Add,
                Instruction::PushConst { value: 2.0 },
                Instruction::Div,
                Instruction::Return,
            ],
        },
        state_rules: vec![StateRule {
            from_state: "active".into(),
            to_state: "completed".into(),
            condition: Some("time_expired".into()),
        }],
        validation_rules: vec![ValidationRule {
            rule_type: ValidationType::GeofenceCheck,
            params: serde_json::json!({"radius_m": 1000}),
        }],
        route_geometry: None,
    };

    let json = serde_json::to_string(&ir).unwrap();
    let deserialized: ActivityIR = serde_json::from_str(&json).unwrap();
    assert_eq!(ir, deserialized);
}
