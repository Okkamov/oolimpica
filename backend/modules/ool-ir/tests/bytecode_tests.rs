//! Tests for the bytecode evaluator.

use std::collections::HashMap;

use chrono::Utc;
use uuid::Uuid;

use ool_domain::ir::{Instruction, ScoringBytecode};
use ool_domain::scoring::ScoringEvent;
use ool_domain::user::UserId;
use ool_ir::error::IrError;
use ool_ir::evaluator::Evaluator;

/// Helper to build a bytecode program from a list of instructions.
fn program(instructions: Vec<Instruction>) -> ScoringBytecode {
    ScoringBytecode { instructions }
}

/// Helper to create an empty variables map.
fn no_vars() -> HashMap<String, f64> {
    HashMap::new()
}

/// Helper to create an empty events slice.
fn no_events() -> Vec<ScoringEvent> {
    vec![]
}

/// Helper to create a scoring event with the given type.
fn event(event_type: &str) -> ScoringEvent {
    ScoringEvent {
        event_type: event_type.to_string(),
        user_id: UserId(Uuid::nil()),
        timestamp: Utc::now(),
        data: serde_json::json!({}),
        source_role: None,
    }
}

// ── Basic stack operations ──────────────────────────────────────────

#[test]
fn test_push_const_and_return() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushConst { value: 42.0 },
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 42.0);
}

#[test]
fn test_arithmetic_addition() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushConst { value: 10.0 },
        Instruction::PushConst { value: 20.0 },
        Instruction::Add,
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 30.0);
}

#[test]
fn test_arithmetic_subtraction() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushConst { value: 50.0 },
        Instruction::PushConst { value: 20.0 },
        Instruction::Sub,
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 30.0);
}

#[test]
fn test_arithmetic_multiplication() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushConst { value: 6.0 },
        Instruction::PushConst { value: 7.0 },
        Instruction::Mul,
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 42.0);
}

#[test]
fn test_arithmetic_division() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushConst { value: 100.0 },
        Instruction::PushConst { value: 4.0 },
        Instruction::Div,
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 25.0);
}

// ── Error conditions ────────────────────────────────────────────────

#[test]
fn test_division_by_zero_returns_error() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushConst { value: 10.0 },
        Instruction::PushConst { value: 0.0 },
        Instruction::Div,
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events());
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), IrError::DivisionByZero));
}

#[test]
fn test_stack_underflow_is_detected() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::Add, // nothing on stack
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events());
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), IrError::StackUnderflow));
}

#[test]
fn test_too_many_instructions_is_rejected() {
    let mut eval = Evaluator::new(3);
    let bc = program(vec![
        Instruction::PushConst { value: 1.0 },
        Instruction::PushConst { value: 2.0 },
        Instruction::Add,
        Instruction::Return, // 4 instructions > max of 3
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events());
    assert!(result.is_err());
    assert!(matches!(
        result.unwrap_err(),
        IrError::TooManyInstructions { count: 4, max: 3 }
    ));
}

// ── Variables ───────────────────────────────────────────────────────

#[test]
fn test_push_var_uses_variable_value() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushVar {
            name: "distance".into(),
        },
        Instruction::Return,
    ]);
    let mut vars = HashMap::new();
    vars.insert("distance".into(), 42.5);
    let result = eval.evaluate(&bc, &vars, &no_events()).unwrap();
    assert_eq!(result, 42.5);
}

#[test]
fn test_push_var_defaults_to_zero_for_missing() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushVar {
            name: "unknown".into(),
        },
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 0.0);
}

// ── Aggregation ─────────────────────────────────────────────────────

#[test]
fn test_aggregate_sum() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushConst { value: 10.0 },
        Instruction::PushConst { value: 20.0 },
        Instruction::PushConst { value: 30.0 },
        Instruction::AggregateSum,
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 60.0);
}

#[test]
fn test_aggregate_avg_empty_returns_zero() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::AggregateAvg,
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 0.0);
}

#[test]
fn test_aggregate_avg_with_values() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushConst { value: 10.0 },
        Instruction::PushConst { value: 20.0 },
        Instruction::PushConst { value: 30.0 },
        Instruction::AggregateAvg,
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 20.0);
}

#[test]
fn test_aggregate_count() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushConst { value: 1.0 },
        Instruction::PushConst { value: 2.0 },
        Instruction::PushConst { value: 3.0 },
        Instruction::AggregateCount,
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 3.0);
}

// ── Comparisons ─────────────────────────────────────────────────────

#[test]
fn test_gt_comparison() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushConst { value: 10.0 },
        Instruction::PushConst { value: 5.0 },
        Instruction::Gt,
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 1.0);
}

#[test]
fn test_lt_comparison() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushConst { value: 3.0 },
        Instruction::PushConst { value: 5.0 },
        Instruction::Lt,
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 1.0);
}

#[test]
fn test_eq_comparison() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::PushConst { value: 7.0 },
        Instruction::PushConst { value: 7.0 },
        Instruction::Eq,
        Instruction::Return,
    ]);
    let result = eval.evaluate(&bc, &no_vars(), &no_events()).unwrap();
    assert_eq!(result, 1.0);
}

// ── FilterEvents ────────────────────────────────────────────────────

#[test]
fn test_filter_events() {
    let mut eval = Evaluator::new(100);
    let bc = program(vec![
        Instruction::FilterEvents {
            condition: "goal".into(),
        },
        Instruction::Return,
    ]);
    let events = vec![
        event("goal"),
        event("foul"),
        event("goal"),
        event("assist"),
    ];
    let result = eval.evaluate(&bc, &no_vars(), &events).unwrap();
    assert_eq!(result, 2.0);
}

// ── Determinism ─────────────────────────────────────────────────────

#[test]
fn test_same_ir_and_events_produce_identical_score_100_times() {
    let bc = program(vec![
        Instruction::PushConst { value: 10.0 },
        Instruction::PushConst { value: 20.0 },
        Instruction::Add,
        Instruction::PushConst { value: 3.0 },
        Instruction::Mul,
        Instruction::Return,
    ]);

    let vars = no_vars();
    let events = no_events();

    let mut eval = Evaluator::new(1000);
    let first = eval.evaluate(&bc, &vars, &events).unwrap();

    for _ in 0..100 {
        let result = eval.evaluate(&bc, &vars, &events).unwrap();
        assert_eq!(
            result, first,
            "evaluator must be deterministic: expected {} but got {}",
            first, result
        );
    }
}
