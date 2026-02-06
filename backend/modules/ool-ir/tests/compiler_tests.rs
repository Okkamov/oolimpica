//! Tests for the wizard-to-IR compiler and IR validation.

use std::collections::HashMap;

use ool_domain::activity::{ActivityType, Locality, Openness, ScoringParameterType};
use ool_domain::ir::{
    ActivityIR, IRStructure, Instruction, ScoringBytecode, IR_MAX_INSTRUCTIONS, IR_SCHEMA_VERSION,
};

use ool_ir::compiler::{compile_from_wizard, ScoringParameterAnswer, WizardAnswers};
use ool_ir::error::IrError;
use ool_ir::evaluator::Evaluator;
use ool_ir::validation::validate_ir;

/// Helper to build standard wizard answers.
fn sample_wizard_answers() -> WizardAnswers {
    WizardAnswers {
        sport_name: "Running".into(),
        activity_type: ActivityType::Individual,
        openness: Openness::Open,
        locality: Locality::Global,
        scoring_params: vec![
            ScoringParameterAnswer {
                name: "distance".into(),
                param_type: ScoringParameterType::Distance,
                weight: 0.6,
            },
            ScoringParameterAnswer {
                name: "time".into(),
                param_type: ScoringParameterType::Time,
                weight: 0.4,
            },
        ],
    }
}

// ── Compiler tests ──────────────────────────────────────────────────

#[test]
fn test_wizard_answers_compile_to_valid_ir() {
    let answers = sample_wizard_answers();
    let ir = compile_from_wizard(&answers).expect("compilation should succeed");

    // The compiled IR should pass validation.
    validate_ir(&ir).expect("compiled IR should be valid");

    // Evaluate with sample variables.
    let mut eval = Evaluator::new(IR_MAX_INSTRUCTIONS);
    let mut vars = HashMap::new();
    vars.insert("distance".into(), 100.0);
    vars.insert("time".into(), 50.0);

    let score = eval
        .evaluate(&ir.scoring_bytecode, &vars, &[])
        .expect("evaluation should succeed");

    // Expected: 100*0.6 + 50*0.4 = 60 + 20 = 80
    assert!(
        (score - 80.0).abs() < f64::EPSILON,
        "expected 80.0, got {}",
        score
    );
}

#[test]
fn test_compiled_ir_has_correct_schema_version() {
    let answers = sample_wizard_answers();
    let ir = compile_from_wizard(&answers).expect("compilation should succeed");
    assert_eq!(ir.schema_version, IR_SCHEMA_VERSION);
}

#[test]
fn test_compiler_rejects_empty_params() {
    let answers = WizardAnswers {
        sport_name: "Empty".into(),
        activity_type: ActivityType::Individual,
        openness: Openness::Open,
        locality: Locality::Local,
        scoring_params: vec![],
    };
    let result = compile_from_wizard(&answers);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), IrError::CompilationFailed(_)));
}

#[test]
fn test_compiled_ir_preserves_structure_fields() {
    let answers = WizardAnswers {
        sport_name: "Cycling".into(),
        activity_type: ActivityType::Group,
        openness: Openness::Limited,
        locality: Locality::Local,
        scoring_params: vec![ScoringParameterAnswer {
            name: "laps".into(),
            param_type: ScoringParameterType::Iterations,
            weight: 1.0,
        }],
    };
    let ir = compile_from_wizard(&answers).unwrap();
    assert_eq!(ir.structure.activity_type, ActivityType::Group);
    assert_eq!(ir.structure.openness, Openness::Limited);
    assert_eq!(ir.structure.locality, Locality::Local);
}

// ── Validation tests ────────────────────────────────────────────────

#[test]
fn test_ir_validation_rejects_too_many_instructions() {
    use ool_domain::activity::TimeConstraint;

    let many_instructions: Vec<Instruction> = (0..IR_MAX_INSTRUCTIONS + 1)
        .map(|_| Instruction::PushConst { value: 1.0 })
        .collect();

    let ir = ActivityIR {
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
            instructions: many_instructions,
        },
        state_rules: vec![],
        validation_rules: vec![],
        route_geometry: None,
    };

    let result = validate_ir(&ir);
    assert!(result.is_err());
    match result.unwrap_err() {
        IrError::ValidationFailed(errors) => {
            assert!(
                errors.iter().any(|e| e.contains("too many instructions")),
                "expected 'too many instructions' error, got: {:?}",
                errors
            );
        }
        other => panic!("expected ValidationFailed, got: {:?}", other),
    }
}

#[test]
fn test_ir_validation_rejects_stack_underflow() {
    use ool_domain::activity::TimeConstraint;

    let ir = ActivityIR {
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
                // Add with nothing on the stack → static underflow
                Instruction::Add,
                Instruction::Return,
            ],
        },
        state_rules: vec![],
        validation_rules: vec![],
        route_geometry: None,
    };

    let result = validate_ir(&ir);
    assert!(result.is_err());
    match result.unwrap_err() {
        IrError::ValidationFailed(errors) => {
            assert!(
                errors.iter().any(|e| e.contains("stack underflow")),
                "expected 'stack underflow' error, got: {:?}",
                errors
            );
        }
        other => panic!("expected ValidationFailed, got: {:?}", other),
    }
}

#[test]
fn test_ir_validation_rejects_bad_schema_version() {
    use ool_domain::activity::TimeConstraint;

    let ir = ActivityIR {
        schema_version: 999, // bad version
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
                Instruction::PushConst { value: 1.0 },
                Instruction::Return,
            ],
        },
        state_rules: vec![],
        validation_rules: vec![],
        route_geometry: None,
    };

    let result = validate_ir(&ir);
    assert!(result.is_err());
    match result.unwrap_err() {
        IrError::ValidationFailed(errors) => {
            assert!(
                errors.iter().any(|e| e.contains("schema version")),
                "expected 'schema version' error, got: {:?}",
                errors
            );
        }
        other => panic!("expected ValidationFailed, got: {:?}", other),
    }
}

#[test]
fn test_valid_ir_passes_validation() {
    use ool_domain::activity::TimeConstraint;

    let ir = ActivityIR {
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
    };

    validate_ir(&ir).expect("valid IR should pass validation");
}
