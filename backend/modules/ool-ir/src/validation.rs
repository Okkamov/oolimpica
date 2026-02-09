//! IR validation — static analysis of Activity IR before execution.

use ool_domain::ir::{ActivityIR, IR_MAX_INSTRUCTIONS, IR_SCHEMA_VERSION, Instruction};

use crate::error::IrError;

/// Validate the given Activity IR.
///
/// Checks:
/// 1. Schema version matches the expected version.
/// 2. Instruction count does not exceed the maximum.
/// 3. Static stack analysis detects no underflows.
pub fn validate_ir(ir: &ActivityIR) -> Result<(), IrError> {
    let mut errors: Vec<String> = Vec::new();

    // 1. Schema version check.
    if ir.schema_version != IR_SCHEMA_VERSION {
        errors.push(format!(
            "unsupported schema version: expected {}, got {}",
            IR_SCHEMA_VERSION, ir.schema_version
        ));
    }

    // 2. Instruction count check.
    let count = ir.scoring_bytecode.instructions.len();
    if count > IR_MAX_INSTRUCTIONS {
        errors.push(format!(
            "too many instructions: {} exceeds maximum of {}",
            count, IR_MAX_INSTRUCTIONS
        ));
    }

    // 3. Static stack analysis.
    if let Err(stack_error) = analyze_stack(&ir.scoring_bytecode.instructions) {
        errors.push(stack_error);
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(IrError::ValidationFailed(errors))
    }
}

/// Walk the instruction list and track stack depth to detect underflow.
///
/// Returns `Ok(())` if the stack depth never goes negative, or an error message.
fn analyze_stack(instructions: &[Instruction]) -> Result<(), String> {
    let mut depth: i64 = 0;

    for (i, instr) in instructions.iter().enumerate() {
        match instr {
            Instruction::PushConst { .. } | Instruction::PushVar { .. } => {
                depth += 1;
            }
            Instruction::Add
            | Instruction::Sub
            | Instruction::Mul
            | Instruction::Div
            | Instruction::Gt
            | Instruction::Lt
            | Instruction::Eq => {
                depth -= 2; // pops two
                if depth < 0 {
                    return Err(format!(
                        "stack underflow at instruction {}: {:?} requires 2 operands but stack depth is {}",
                        i,
                        instr,
                        depth + 2
                    ));
                }
                depth += 1; // pushes one result
            }
            Instruction::FilterEvents { .. } => {
                // pushes the count onto the stack
                depth += 1;
            }
            Instruction::AggregateSum | Instruction::AggregateAvg | Instruction::AggregateCount => {
                // Consumes all stack elements and pushes one result.
                // After aggregation stack depth becomes 1 (if there was anything).
                // If stack is empty, these still push a result (0 or count=0).
                depth = 1;
            }
            Instruction::Return => {
                depth -= 1;
                if depth < 0 {
                    return Err(format!(
                        "stack underflow at instruction {}: Return requires 1 value but stack is empty",
                        i
                    ));
                }
                // After return, execution stops, but we continue analysis conservatively.
                // Reset depth for any code after return (dead code).
                break;
            }
        }
    }

    Ok(())
}
