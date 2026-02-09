//! Stack-machine bytecode evaluator.
//!
//! Executes [`ScoringBytecode`] deterministically: same IR + same events = same score.

use std::collections::HashMap;

use ool_domain::ir::{Instruction, ScoringBytecode};
use ool_domain::scoring::ScoringEvent;

use crate::error::IrError;

/// A stack-machine evaluator that executes scoring bytecode.
pub struct Evaluator {
    stack: Vec<f64>,
    max_instructions: usize,
}

impl Evaluator {
    /// Create a new evaluator with the given instruction limit.
    pub fn new(max_instructions: usize) -> Self {
        Self {
            stack: Vec::new(),
            max_instructions,
        }
    }

    /// Evaluate the given bytecode with the provided variables and events.
    ///
    /// Returns the final score (top of stack after `Return`), or an error.
    pub fn evaluate(
        &mut self,
        bytecode: &ScoringBytecode,
        variables: &HashMap<String, f64>,
        events: &[ScoringEvent],
    ) -> Result<f64, IrError> {
        let instruction_count = bytecode.instructions.len();
        if instruction_count > self.max_instructions {
            return Err(IrError::TooManyInstructions {
                count: instruction_count,
                max: self.max_instructions,
            });
        }

        self.stack.clear();

        for instruction in &bytecode.instructions {
            match instruction {
                Instruction::PushConst { value } => {
                    self.stack.push(*value);
                }

                Instruction::PushVar { name } => {
                    let value = variables.get(name).copied().unwrap_or(0.0);
                    self.stack.push(value);
                }

                Instruction::Add => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.stack.push(a + b);
                }

                Instruction::Sub => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.stack.push(a - b);
                }

                Instruction::Mul => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.stack.push(a * b);
                }

                Instruction::Div => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    if b == 0.0 {
                        return Err(IrError::DivisionByZero);
                    }
                    self.stack.push(a / b);
                }

                Instruction::Gt => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.stack.push(if a > b { 1.0 } else { 0.0 });
                }

                Instruction::Lt => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.stack.push(if a < b { 1.0 } else { 0.0 });
                }

                Instruction::Eq => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.stack.push(if (a - b).abs() < f64::EPSILON {
                        1.0
                    } else {
                        0.0
                    });
                }

                Instruction::FilterEvents { condition } => {
                    // Filter events by matching event_type to the condition string,
                    // then push the count of matching events onto the stack.
                    let count = events.iter().filter(|e| e.event_type == *condition).count();
                    self.stack.push(count as f64);
                }

                Instruction::AggregateSum => {
                    let sum: f64 = self.stack.drain(..).sum();
                    self.stack.push(sum);
                }

                Instruction::AggregateAvg => {
                    if self.stack.is_empty() {
                        self.stack.push(0.0);
                    } else {
                        let len = self.stack.len() as f64;
                        let sum: f64 = self.stack.drain(..).sum();
                        self.stack.push(sum / len);
                    }
                }

                Instruction::AggregateCount => {
                    let count = self.stack.len() as f64;
                    self.stack.clear();
                    self.stack.push(count);
                }

                Instruction::Return => {
                    return self.pop();
                }
            }
        }

        // If no Return instruction was encountered, return top of stack or 0.
        self.pop().or(Ok(0.0))
    }

    /// Pop a value from the stack, or return StackUnderflow.
    fn pop(&mut self) -> Result<f64, IrError> {
        self.stack.pop().ok_or(IrError::StackUnderflow)
    }
}
