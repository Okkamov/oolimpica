//! Wizard answers → Activity IR compiler.
//!
//! Transforms structured wizard responses into a valid, deterministic Activity IR.

use ool_domain::activity::{
    ActivityType, Locality, Openness, ScoringParameterType, TimeConstraint,
};
use ool_domain::ir::{
    ActivityIR, IRStructure, Instruction, ScoringBytecode, IR_SCHEMA_VERSION,
};

use crate::error::IrError;

/// A single scoring parameter answer from the wizard.
#[derive(Debug, Clone)]
pub struct ScoringParameterAnswer {
    pub name: String,
    pub param_type: ScoringParameterType,
    pub weight: f64,
}

/// The complete set of wizard answers used to compile an Activity IR.
#[derive(Debug, Clone)]
pub struct WizardAnswers {
    pub sport_name: String,
    pub activity_type: ActivityType,
    pub openness: Openness,
    pub locality: Locality,
    pub scoring_params: Vec<ScoringParameterAnswer>,
}

/// Compile wizard answers into a valid Activity IR.
///
/// Generates a weighted-sum scoring formula:
///   score = Σ (param_value × weight)
///
/// The bytecode pushes each parameter variable, multiplies by its weight,
/// and accumulates via addition, then returns the result.
pub fn compile_from_wizard(answers: &WizardAnswers) -> Result<ActivityIR, IrError> {
    if answers.scoring_params.is_empty() {
        return Err(IrError::CompilationFailed(
            "at least one scoring parameter is required".into(),
        ));
    }

    let instructions = build_weighted_sum_bytecode(&answers.scoring_params);

    let ir = ActivityIR {
        schema_version: IR_SCHEMA_VERSION,
        structure: IRStructure {
            activity_type: answers.activity_type,
            openness: answers.openness,
            locality: answers.locality,
            time_constraint: TimeConstraint::Unbounded,
            roles: vec![],
            data_sources: vec![],
        },
        scoring_bytecode: ScoringBytecode { instructions },
        state_rules: vec![],
        validation_rules: vec![],
        route_geometry: None,
    };

    // Validate the generated IR before returning.
    crate::validation::validate_ir(&ir)?;

    Ok(ir)
}

/// Build bytecode for a weighted sum: Σ (var_i × weight_i).
///
/// For N parameters, generates:
///   PushVar(p1), PushConst(w1), Mul,
///   PushVar(p2), PushConst(w2), Mul, Add,
///   ...
///   PushVar(pN), PushConst(wN), Mul, Add,
///   Return
fn build_weighted_sum_bytecode(params: &[ScoringParameterAnswer]) -> Vec<Instruction> {
    let mut instructions = Vec::new();

    for (i, param) in params.iter().enumerate() {
        instructions.push(Instruction::PushVar {
            name: param.name.clone(),
        });
        instructions.push(Instruction::PushConst {
            value: param.weight,
        });
        instructions.push(Instruction::Mul);

        // After the first weighted value, add each subsequent product to the accumulator.
        if i > 0 {
            instructions.push(Instruction::Add);
        }
    }

    instructions.push(Instruction::Return);
    instructions
}
