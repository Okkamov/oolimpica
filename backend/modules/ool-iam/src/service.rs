//! IAM service — high-level authorization façade.

use crate::error::IamError;
use crate::policy::{self, Action, PolicyContext, Resource, Subject};

/// The IAM service wraps policy evaluation and provides a convenient
/// `Result`-returning API for use in request handlers.
#[derive(Debug, Default)]
pub struct IamService {
    // Future: policy cache, audit sink, etc.
}

impl IamService {
    /// Create a new `IamService`.
    pub fn new() -> Self {
        Self {}
    }

    /// Check whether `subject` is allowed to perform `action` on `resource`.
    ///
    /// Returns `Ok(())` if the action is permitted, or
    /// `Err(IamError::AccessDenied)` otherwise.
    pub fn check_permission(
        &self,
        subject: &Subject,
        action: Action,
        resource: &Resource,
        context: &PolicyContext,
    ) -> Result<(), IamError> {
        if policy::can(subject, action, resource, context) {
            Ok(())
        } else {
            Err(IamError::AccessDenied(format!(
                "user {} cannot {:?} on {:?}",
                subject.user_id, action, resource.resource_type,
            )))
        }
    }
}
