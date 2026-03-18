//! Activity definition and instance route handlers.
//!
//! Provides CRUD for activity definitions (create, list, get, publish, deprecate)
//! and instance management (create instance, transition state). All mutating
//! endpoints require an authenticated user via [`AuthUser`].

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde_json::{Value, json};
use uuid::Uuid;

use ool_activity::error::ActivityError;
use ool_activity::handlers::{
    ActivityDefinitionResponse, ActivityInstanceResponse, CreateDefinitionRequest,
    CreateInstanceRequest, ListDefinitionsQuery, TransitionInstanceRequest,
};
use ool_db::{ActivityFilter, DbError};
use ool_domain::activity::{ActivityId, ActivityInstanceId, NewActivityDefinition};

use crate::extractors::AuthUser;
use crate::state::SharedState;

type ApiError = (StatusCode, Json<Value>);

fn internal_error(e: impl std::fmt::Display) -> ApiError {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error": e.to_string()})),
    )
}

fn not_found(msg: &str) -> ApiError {
    (StatusCode::NOT_FOUND, Json(json!({"error": msg})))
}

fn bad_request(msg: &str) -> ApiError {
    (StatusCode::BAD_REQUEST, Json(json!({"error": msg})))
}

/// Map an [`ActivityError`] to the appropriate HTTP status code and JSON body.
fn activity_error(e: ActivityError) -> ApiError {
    match &e {
        ActivityError::DefinitionNotFound(_) | ActivityError::InstanceNotFound(_) => {
            not_found(&e.to_string())
        }
        ActivityError::InvalidDefinitionState { .. }
        | ActivityError::InvalidStateTransition { .. }
        | ActivityError::DefinitionNotPublished => bad_request(&e.to_string()),
        ActivityError::InstanceStateMismatch { .. } => {
            (StatusCode::CONFLICT, Json(json!({"error": e.to_string()})))
        }
        ActivityError::Database(DbError::NotFound(_)) => not_found(&e.to_string()),
        ActivityError::Database(DbError::CheckViolation(_))
        | ActivityError::Database(DbError::ForeignKeyViolation(_)) => bad_request(&e.to_string()),
        _ => internal_error(e),
    }
}

/// Build the `/activities` router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/", post(create_definition).get(list_definitions))
        .route("/{activity_id}", get(get_definition))
        .route("/{activity_id}/publish", post(publish_definition))
        .route("/{activity_id}/deprecate", post(deprecate_definition))
        .route("/{activity_id}/instances", post(create_instance))
        .route(
            "/{activity_id}/instances/{instance_id}/transition",
            post(transition_instance),
        )
}

/// `POST /activities` — create a new activity definition in Draft state.
///
/// The authenticated user becomes the definition's author. The request body
/// maps to [`NewActivityDefinition`] with sensible defaults for fields not
/// exposed in the API (e.g. `data_sources` defaults to empty).
async fn create_definition(
    State(state): State<SharedState>,
    auth: AuthUser,
    Json(body): Json<CreateDefinitionRequest>,
) -> Result<(StatusCode, Json<ActivityDefinitionResponse>), ApiError> {
    let new_def = NewActivityDefinition {
        sport_id: body.sport_id,
        route_id: body.route_id,
        name: body.name,
        description: body.description,
        activity_type: body.activity_type,
        openness: body.openness,
        locality: body.locality,
        time_constraint: body.time_constraint,
        roles: body.roles,
        data_sources: Vec::new(),
        scoring: body.scoring,
        additional_settings: body.additional_settings,
        parent_id: body.parent_id,
    };

    let def = state
        .activity
        .create_definition(auth.user_id, &new_def)
        .await
        .map_err(activity_error)?;

    Ok((StatusCode::CREATED, Json(definition_response(def))))
}

/// `GET /activities` — list activity definitions with optional filters.
///
/// Supports filtering by sport, activity type, lifecycle state, and
/// standard limit/offset pagination via query parameters.
async fn list_definitions(
    State(state): State<SharedState>,
    _auth: AuthUser,
    Query(query): Query<ListDefinitionsQuery>,
) -> Result<Json<Vec<ActivityDefinitionResponse>>, ApiError> {
    let filter = ActivityFilter {
        sport_id: query.sport_id,
        activity_type: query.activity_type,
        state: query.state,
        author_id: None,
        limit: query.limit,
        offset: query.offset,
    };

    let defs = state
        .activity
        .list_definitions(&filter)
        .await
        .map_err(activity_error)?;

    let response: Vec<ActivityDefinitionResponse> = defs
        .into_iter()
        .map(|def| ActivityDefinitionResponse {
            id: def.id,
            version: def.version,
            author_id: def.author_id.to_string(),
            sport_id: def.sport_id,
            route_id: def.route_id,
            name: def.name,
            description: def.description,
            activity_type: def.activity_type,
            openness: def.openness,
            locality: def.locality,
            state: def.state,
            created_at: def.created_at.to_rfc3339(),
            updated_at: def.updated_at.to_rfc3339(),
        })
        .collect();

    Ok(Json(response))
}

/// `GET /activities/{activity_id}` — retrieve a single activity definition.
///
/// Returns 404 if the definition does not exist.
async fn get_definition(
    State(state): State<SharedState>,
    _auth: AuthUser,
    Path(activity_id): Path<Uuid>,
) -> Result<Json<ActivityDefinitionResponse>, ApiError> {
    let def = state
        .activity
        .get_definition(ActivityId(activity_id))
        .await
        .map_err(activity_error)?;

    Ok(Json(ActivityDefinitionResponse {
        id: def.id,
        version: def.version,
        author_id: def.author_id.to_string(),
        sport_id: def.sport_id,
        route_id: def.route_id,
        name: def.name,
        description: def.description,
        activity_type: def.activity_type,
        openness: def.openness,
        locality: def.locality,
        state: def.state,
        created_at: def.created_at.to_rfc3339(),
        updated_at: def.updated_at.to_rfc3339(),
    }))
}

/// `POST /activities/{activity_id}/publish` — publish a draft definition.
///
/// Transitions the definition from `Draft` to `Published`, making it
/// available for instance creation. Returns 400 if the definition is not
/// in Draft state.
async fn publish_definition(
    State(state): State<SharedState>,
    _auth: AuthUser,
    Path(activity_id): Path<Uuid>,
) -> Result<Json<ActivityDefinitionResponse>, ApiError> {
    let definition = state
        .activity
        .publish_definition(ActivityId(activity_id))
        .await
        .map_err(activity_error)?;

    Ok(Json(definition_response(definition)))
}

/// `POST /activities/{activity_id}/deprecate` — deprecate a published definition.
///
/// Transitions the definition from `Published` to `Deprecated`, preventing
/// new instance creation. Returns 400 if the definition is not in Published state.
async fn deprecate_definition(
    State(state): State<SharedState>,
    _auth: AuthUser,
    Path(activity_id): Path<Uuid>,
) -> Result<Json<ActivityDefinitionResponse>, ApiError> {
    let definition = state
        .activity
        .deprecate_definition(ActivityId(activity_id))
        .await
        .map_err(activity_error)?;

    Ok(Json(definition_response(definition)))
}

/// `POST /activities/{activity_id}/instances` — create a new activity instance.
///
/// Instantiates the specified published definition. The instance starts in
/// `Draft` state. Returns 400 if the definition is not published.
async fn create_instance(
    State(state): State<SharedState>,
    _auth: AuthUser,
    Path(activity_id): Path<Uuid>,
    body: Option<Json<CreateInstanceRequest>>,
) -> Result<(StatusCode, Json<ActivityInstanceResponse>), ApiError> {
    if let Some(Json(body)) = body
        && body.definition_id != ActivityId(activity_id)
    {
        return Err(bad_request("definition_id does not match path activity_id"));
    }

    let instance = state
        .activity
        .create_instance(ActivityId(activity_id))
        .await
        .map_err(activity_error)?;

    Ok((StatusCode::CREATED, Json(instance_response(instance))))
}

/// `POST /activities/{activity_id}/instances/{instance_id}/transition` — transition instance state.
///
/// Validates the requested state transition against the activity state machine.
/// The caller must provide the current state for optimistic concurrency control.
/// Returns 400 if the transition is invalid.
async fn transition_instance(
    State(state): State<SharedState>,
    _auth: AuthUser,
    Path((activity_id, instance_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<TransitionInstanceRequest>,
) -> Result<Json<ActivityInstanceResponse>, ApiError> {
    let instance = state
        .activity
        .transition_instance(
            ActivityId(activity_id),
            ActivityInstanceId(instance_id),
            body.current_state,
            body.target_state,
        )
        .await
        .map_err(activity_error)?;

    Ok(Json(instance_response(instance)))
}

fn definition_response(
    def: ool_domain::activity::ActivityDefinition,
) -> ActivityDefinitionResponse {
    ActivityDefinitionResponse {
        id: def.id,
        version: def.version,
        author_id: def.author_id.to_string(),
        sport_id: def.sport_id,
        route_id: def.route_id,
        name: def.name,
        description: def.description,
        activity_type: def.activity_type,
        openness: def.openness,
        locality: def.locality,
        state: def.state,
        created_at: def.created_at.to_rfc3339(),
        updated_at: def.updated_at.to_rfc3339(),
    }
}

fn instance_response(instance: ool_domain::activity::ActivityInstance) -> ActivityInstanceResponse {
    ActivityInstanceResponse {
        id: instance.id,
        definition_id: instance.definition_id,
        state: instance.state,
        started_at: instance.started_at.map(|t| t.to_rfc3339()),
        completed_at: instance.completed_at.map(|t| t.to_rfc3339()),
        created_at: instance.created_at.to_rfc3339(),
        updated_at: instance.updated_at.to_rfc3339(),
    }
}
