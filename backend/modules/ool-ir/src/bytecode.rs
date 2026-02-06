//! Bytecode utilities and re-exports.
//!
//! This module re-exports the core bytecode types from `ool-domain::ir`
//! and provides convenience helpers for constructing bytecode programs.

pub use ool_domain::ir::{
    ActivityIR, IRStructure, Instruction, ScoringBytecode, StateRule, ValidationRule,
    ValidationType, IR_MAX_INSTRUCTIONS, IR_SCHEMA_VERSION,
};

/// Helper to create a simple bytecode program that returns a constant value.
pub fn constant_program(value: f64) -> ScoringBytecode {
    ScoringBytecode {
        instructions: vec![Instruction::PushConst { value }, Instruction::Return],
    }
}

/// Helper to create a bytecode program from a list of instructions.
pub fn program(instructions: Vec<Instruction>) -> ScoringBytecode {
    ScoringBytecode { instructions }
}
