//! Scoring engine — rule evaluation and score computation.
//!
//! The [`ScoringEngine`] takes a [`ScoringConfig`] and computes scores from
//! a sequence of [`ScoringEvent`]s by evaluating each configured parameter
//! and summing `weight * extracted_value`.

use ool_domain::activity::{RankOrder, ScoringConfig, ScoringParameter, ScoringParameterType};
use ool_domain::scoring::ScoringEvent;

/// Engine that computes scores from events according to a [`ScoringConfig`].
///
/// # Usage
///
/// ```ignore
/// let engine = ScoringEngine::new(config);
/// let score = engine.compute_score(&events);
/// ```
#[derive(Debug, Clone)]
pub struct ScoringEngine {
    /// The scoring configuration driving this engine.
    config: ScoringConfig,
}

impl ScoringEngine {
    /// Create a new scoring engine with the given configuration.
    pub fn new(config: ScoringConfig) -> Self {
        Self { config }
    }

    /// Return a reference to the underlying scoring configuration.
    pub fn config(&self) -> &ScoringConfig {
        &self.config
    }

    /// Return the configured rank order.
    pub fn rank_order(&self) -> RankOrder {
        self.config.rank_order
    }

    /// Compute a weighted score from a slice of scoring events.
    ///
    /// For each parameter in the configuration, the engine extracts the
    /// relevant numeric value from the events and multiplies by the
    /// parameter's weight. The final score is the sum of all weighted values.
    ///
    /// Returns `0.0` when the event slice is empty.
    pub fn compute_score(&self, events: &[ScoringEvent]) -> f64 {
        if events.is_empty() {
            return 0.0;
        }

        self.config
            .parameters
            .iter()
            .map(|param| self.evaluate_parameter(param, events))
            .sum()
    }

    /// Extract and weight a single scoring parameter from the event stream.
    ///
    /// The raw value is extracted based on the parameter type, then
    /// multiplied by the parameter's weight.
    pub fn evaluate_parameter(&self, param: &ScoringParameter, events: &[ScoringEvent]) -> f64 {
        let raw = Self::extract_raw_value(&param.param_type, events);
        raw * param.weight
    }

    /// Extract the raw (unweighted) numeric value for a parameter type by
    /// scanning through events and summing matching fields.
    fn extract_raw_value(param_type: &ScoringParameterType, events: &[ScoringEvent]) -> f64 {
        events
            .iter()
            .map(|event| Self::extract_from_event(param_type, event))
            .sum()
    }

    /// Extract a numeric value from a single event based on the parameter type.
    ///
    /// Field lookup order per type:
    /// - **Time**: `data["time"]` or `data["elapsed_seconds"]`
    /// - **Distance**: `data["distance"]` or `data["distance_meters"]`
    /// - **Iterations**: `data["iterations"]` or `data["count"]`
    /// - **Custom**: `data["value"]`
    fn extract_from_event(param_type: &ScoringParameterType, event: &ScoringEvent) -> f64 {
        match param_type {
            ScoringParameterType::Time => {
                Self::try_f64(&event.data, "time")
                    .or_else(|| Self::try_f64(&event.data, "elapsed_seconds"))
                    .unwrap_or(0.0)
            }
            ScoringParameterType::Distance => {
                Self::try_f64(&event.data, "distance")
                    .or_else(|| Self::try_f64(&event.data, "distance_meters"))
                    .unwrap_or(0.0)
            }
            ScoringParameterType::Iterations => {
                Self::try_f64(&event.data, "iterations")
                    .or_else(|| Self::try_f64(&event.data, "count"))
                    .unwrap_or(0.0)
            }
            ScoringParameterType::Custom => {
                Self::try_f64(&event.data, "value").unwrap_or(0.0)
            }
        }
    }

    /// Try to read a numeric field from a JSON value.
    fn try_f64(data: &serde_json::Value, key: &str) -> Option<f64> {
        data.get(key).and_then(|v| v.as_f64())
    }
}
