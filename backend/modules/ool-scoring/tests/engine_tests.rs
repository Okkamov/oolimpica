//! Tests for the scoring engine.

use chrono::Utc;
use ool_domain::activity::{RankOrder, ScoringConfig, ScoringParameter, ScoringParameterType};
use ool_domain::scoring::ScoringEvent;
use ool_domain::user::UserId;
use ool_scoring::engine::ScoringEngine;
use serde_json::json;

/// Helper to create a scoring event with arbitrary JSON data.
fn make_event(data: serde_json::Value) -> ScoringEvent {
    ScoringEvent {
        event_type: "test".to_string(),
        user_id: UserId::nil(),
        timestamp: Utc::now(),
        data,
        source_role: None,
    }
}

/// Helper to build a simple config with given parameters and rank order.
fn make_config(parameters: Vec<ScoringParameter>, rank_order: RankOrder) -> ScoringConfig {
    ScoringConfig {
        parameters,
        formula: None,
        dsl_code: None,
        rank_order,
    }
}

#[test]
fn test_single_time_parameter() {
    let config = make_config(
        vec![ScoringParameter {
            name: "elapsed".to_string(),
            param_type: ScoringParameterType::Time,
            weight: 1.0,
        }],
        RankOrder::Asc,
    );
    let engine = ScoringEngine::new(config);

    let events = vec![make_event(json!({"time": 42.5}))];
    let score = engine.compute_score(&events);

    assert!((score - 42.5).abs() < f64::EPSILON);
}

#[test]
fn test_single_time_parameter_elapsed_seconds() {
    let config = make_config(
        vec![ScoringParameter {
            name: "elapsed".to_string(),
            param_type: ScoringParameterType::Time,
            weight: 1.0,
        }],
        RankOrder::Asc,
    );
    let engine = ScoringEngine::new(config);

    let events = vec![make_event(json!({"elapsed_seconds": 100.0}))];
    let score = engine.compute_score(&events);

    assert!((score - 100.0).abs() < f64::EPSILON);
}

#[test]
fn test_single_distance_parameter() {
    let config = make_config(
        vec![ScoringParameter {
            name: "dist".to_string(),
            param_type: ScoringParameterType::Distance,
            weight: 2.0,
        }],
        RankOrder::Desc,
    );
    let engine = ScoringEngine::new(config);

    let events = vec![make_event(json!({"distance": 10.0}))];
    let score = engine.compute_score(&events);

    // 10.0 * 2.0 = 20.0
    assert!((score - 20.0).abs() < f64::EPSILON);
}

#[test]
fn test_single_iterations_parameter() {
    let config = make_config(
        vec![ScoringParameter {
            name: "reps".to_string(),
            param_type: ScoringParameterType::Iterations,
            weight: 1.5,
        }],
        RankOrder::Desc,
    );
    let engine = ScoringEngine::new(config);

    let events = vec![make_event(json!({"count": 8.0}))];
    let score = engine.compute_score(&events);

    // 8.0 * 1.5 = 12.0
    assert!((score - 12.0).abs() < f64::EPSILON);
}

#[test]
fn test_single_custom_parameter() {
    let config = make_config(
        vec![ScoringParameter {
            name: "style_points".to_string(),
            param_type: ScoringParameterType::Custom,
            weight: 1.0,
        }],
        RankOrder::Desc,
    );
    let engine = ScoringEngine::new(config);

    let events = vec![make_event(json!({"value": 95.0}))];
    let score = engine.compute_score(&events);

    assert!((score - 95.0).abs() < f64::EPSILON);
}

#[test]
fn test_multi_parameter_weighted_scoring() {
    let config = make_config(
        vec![
            ScoringParameter {
                name: "time".to_string(),
                param_type: ScoringParameterType::Time,
                weight: 0.5,
            },
            ScoringParameter {
                name: "distance".to_string(),
                param_type: ScoringParameterType::Distance,
                weight: 0.3,
            },
            ScoringParameter {
                name: "style".to_string(),
                param_type: ScoringParameterType::Custom,
                weight: 0.2,
            },
        ],
        RankOrder::Desc,
    );
    let engine = ScoringEngine::new(config);

    let events = vec![make_event(
        json!({"time": 100.0, "distance": 50.0, "value": 80.0}),
    )];
    let score = engine.compute_score(&events);

    // 100*0.5 + 50*0.3 + 80*0.2 = 50 + 15 + 16 = 81
    assert!((score - 81.0).abs() < f64::EPSILON);
}

#[test]
fn test_multiple_events_summed() {
    let config = make_config(
        vec![ScoringParameter {
            name: "laps".to_string(),
            param_type: ScoringParameterType::Iterations,
            weight: 1.0,
        }],
        RankOrder::Desc,
    );
    let engine = ScoringEngine::new(config);

    let events = vec![
        make_event(json!({"iterations": 3.0})),
        make_event(json!({"iterations": 5.0})),
        make_event(json!({"count": 2.0})),
    ];
    let score = engine.compute_score(&events);

    // (3 + 5 + 2) * 1.0 = 10.0
    assert!((score - 10.0).abs() < f64::EPSILON);
}

#[test]
fn test_empty_events_returns_zero() {
    let config = make_config(
        vec![ScoringParameter {
            name: "anything".to_string(),
            param_type: ScoringParameterType::Time,
            weight: 5.0,
        }],
        RankOrder::Desc,
    );
    let engine = ScoringEngine::new(config);

    let score = engine.compute_score(&[]);
    assert!((score - 0.0).abs() < f64::EPSILON);
}

#[test]
fn test_missing_field_yields_zero() {
    let config = make_config(
        vec![ScoringParameter {
            name: "elapsed".to_string(),
            param_type: ScoringParameterType::Time,
            weight: 1.0,
        }],
        RankOrder::Asc,
    );
    let engine = ScoringEngine::new(config);

    // Event has no "time" or "elapsed_seconds" field
    let events = vec![make_event(json!({"distance": 42.0}))];
    let score = engine.compute_score(&events);

    assert!((score - 0.0).abs() < f64::EPSILON);
}

#[test]
fn test_rank_order_asc_is_preserved() {
    let config = make_config(
        vec![ScoringParameter {
            name: "elapsed".to_string(),
            param_type: ScoringParameterType::Time,
            weight: 1.0,
        }],
        RankOrder::Asc,
    );
    let engine = ScoringEngine::new(config);

    assert_eq!(engine.rank_order(), RankOrder::Asc);

    // In Asc mode, lower scores are better. Verify engine preserves config.
    let fast = engine.compute_score(&[make_event(json!({"time": 10.0}))]);
    let slow = engine.compute_score(&[make_event(json!({"time": 50.0}))]);

    // Sorting ascending: fast (10) < slow (50) → fast wins
    assert!(fast < slow);
}

#[test]
fn test_rank_order_desc_is_preserved() {
    let config = make_config(
        vec![ScoringParameter {
            name: "points".to_string(),
            param_type: ScoringParameterType::Custom,
            weight: 1.0,
        }],
        RankOrder::Desc,
    );
    let engine = ScoringEngine::new(config);

    assert_eq!(engine.rank_order(), RankOrder::Desc);

    // In Desc mode, higher scores are better.
    let high = engine.compute_score(&[make_event(json!({"value": 90.0}))]);
    let low = engine.compute_score(&[make_event(json!({"value": 30.0}))]);

    // Sorting descending: high (90) > low (30) → high wins
    assert!(high > low);
}

#[test]
fn test_evaluate_single_parameter() {
    let config = make_config(vec![], RankOrder::Desc);
    let engine = ScoringEngine::new(config);

    let param = ScoringParameter {
        name: "distance".to_string(),
        param_type: ScoringParameterType::Distance,
        weight: 3.0,
    };

    let events = vec![
        make_event(json!({"distance_meters": 100.0})),
        make_event(json!({"distance": 50.0})),
    ];

    let result = engine.evaluate_parameter(&param, &events);

    // (100 + 50) * 3.0 = 450.0
    assert!((result - 450.0).abs() < f64::EPSILON);
}
