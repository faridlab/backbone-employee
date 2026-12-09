use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::DataSubjectRight;
use super::DsarStatus;

/// Strongly-typed ID for `DataSubjectRequest`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DataSubjectRequestId(pub Uuid);

impl DataSubjectRequestId {
    #[must_use]
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }
    #[must_use]
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }
    #[must_use]
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl std::fmt::Display for DataSubjectRequestId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for DataSubjectRequestId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for DataSubjectRequestId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<DataSubjectRequestId> for Uuid {
    fn from(id: DataSubjectRequestId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for DataSubjectRequestId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for DataSubjectRequestId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataSubjectRequest {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub request_type: DataSubjectRight,
    pub status: DsarStatus,
    pub requested_at: DateTime<Utc>,
    pub fulfilled_at: Option<DateTime<Utc>>,
    pub response: Option<serde_json::Value>,
    pub note: Option<String>,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl DataSubjectRequest {
    /// Create a builder for `DataSubjectRequest`
    #[must_use]
    pub fn builder() -> DataSubjectRequestBuilder {
        <DataSubjectRequestBuilder as Default>::default()
    }

    /// Create a new `DataSubjectRequest` with required fields
    #[must_use]
    pub fn new(
        employee_id: Uuid,
        request_type: DataSubjectRight,
        status: DsarStatus,
        requested_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            employee_id,
            request_type,
            status,
            requested_at,
            fulfilled_at: None,
            response: None,
            note: None,
            metadata: AuditMetadata::default(),
        }
    }

    /// Get the entity's unique identifier
    #[must_use]
    pub fn id(&self) -> &Uuid {
        &self.id
    }

    /// Get a strongly-typed ID for this entity
    #[must_use]
    pub fn typed_id(&self) -> DataSubjectRequestId {
        DataSubjectRequestId(self.id)
    }

    /// Get when this entity was created
    #[must_use]
    pub fn created_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.created_at.as_ref()
    }

    /// Get when this entity was last updated
    #[must_use]
    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.updated_at.as_ref()
    }

    /// Check if this entity is soft deleted
    #[must_use]
    pub fn is_deleted(&self) -> bool {
        self.metadata.deleted_at.is_some()
    }

    /// Check if this entity is active (not deleted)
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.metadata.deleted_at.is_none()
    }

    /// Get when this entity was deleted
    #[must_use]
    pub fn deleted_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.deleted_at.as_ref()
    }

    /// Get who created this entity
    #[must_use]
    pub fn created_by(&self) -> Option<&Uuid> {
        self.metadata.created_by.as_ref()
    }

    /// Get who last updated this entity
    #[must_use]
    pub fn updated_by(&self) -> Option<&Uuid> {
        self.metadata.updated_by.as_ref()
    }

    /// Get who deleted this entity
    #[must_use]
    pub fn deleted_by(&self) -> Option<&Uuid> {
        self.metadata.deleted_by.as_ref()
    }

    /// Get the current status
    #[must_use]
    pub fn status(&self) -> &DsarStatus {
        &self.status
    }

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `fulfilled_at` field (chainable)
    #[must_use]
    pub fn with_fulfilled_at(mut self, value: DateTime<Utc>) -> Self {
        self.fulfilled_at = Some(value);
        self
    }

    /// Set the `response` field (chainable)
    #[must_use]
    pub fn with_response(mut self, value: serde_json::Value) -> Self {
        self.response = Some(value);
        self
    }

    /// Set the `note` field (chainable)
    #[must_use]
    pub fn with_note(mut self, value: String) -> Self {
        self.note = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "employee_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.employee_id = v;
                    }
                }
                "request_type" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.request_type = v;
                    }
                }
                "status" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.status = v;
                    }
                }
                "requested_at" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.requested_at = v;
                    }
                }
                "fulfilled_at" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.fulfilled_at = v;
                    }
                }
                "response" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.response = v;
                    }
                }
                "note" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.note = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for DataSubjectRequest {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "DataSubjectRequest"
    }
}

impl backbone_core::PersistentEntity for DataSubjectRequest {
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[backbone_core::Reference::new(
            "employee_id",
            "employee.employees",
            "id",
        )];
        REFERENCES
    }
    fn entity_id(&self) -> String {
        self.id.to_string()
    }
    fn set_entity_id(&mut self, id: String) {
        if let Ok(key) = uuid::Uuid::parse_str(&id) {
            self.id = key;
        }
    }
    fn created_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.created_at
    }
    fn set_created_at(&mut self, ts: chrono::DateTime<chrono::Utc>) {
        self.metadata.created_at = Some(ts);
    }
    fn updated_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.updated_at
    }
    fn set_updated_at(&mut self, ts: chrono::DateTime<chrono::Utc>) {
        self.metadata.updated_at = Some(ts);
    }
    fn deleted_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.deleted_at
    }
    fn set_deleted_at(&mut self, ts: Option<chrono::DateTime<chrono::Utc>>) {
        self.metadata.deleted_at = ts;
    }
}

impl backbone_orm::EntityRepoMeta for DataSubjectRequest {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("employee_id".to_string(), "uuid".to_string());
        m.insert("request_type".to_string(), "data_subject_right".to_string());
        m.insert("status".to_string(), "dsar_status".to_string());
        m.insert("requested_at".to_string(), "timestamptz".to_string());
        m.insert("fulfilled_at".to_string(), "timestamptz".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &[]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("employee", "employees", "employeeId")]
    }
}

/// Builder for the `DataSubjectRequest` entity
///
/// Provides a fluent API for constructing `DataSubjectRequest` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct DataSubjectRequestBuilder {
    employee_id: Option<Uuid>,
    request_type: Option<DataSubjectRight>,
    status: Option<DsarStatus>,
    requested_at: Option<DateTime<Utc>>,
    fulfilled_at: Option<DateTime<Utc>>,
    response: Option<serde_json::Value>,
    note: Option<String>,
}

impl DataSubjectRequestBuilder {
    /// Set the `employee_id` field (required)
    #[must_use]
    pub fn employee_id(mut self, value: Uuid) -> Self {
        self.employee_id = Some(value);
        self
    }

    /// Set the `request_type` field (required)
    #[must_use]
    pub fn request_type(mut self, value: DataSubjectRight) -> Self {
        self.request_type = Some(value);
        self
    }

    /// Set the `status` field (default: `DsarStatus::default()`)
    #[must_use]
    pub fn status(mut self, value: DsarStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Set the `requested_at` field (default: the time `build_at` is given)
    #[must_use]
    pub fn requested_at(mut self, value: DateTime<Utc>) -> Self {
        self.requested_at = Some(value);
        self
    }

    /// Set the `fulfilled_at` field (optional)
    #[must_use]
    pub fn fulfilled_at(mut self, value: DateTime<Utc>) -> Self {
        self.fulfilled_at = Some(value);
        self
    }

    /// Set the `response` field (optional)
    #[must_use]
    pub fn response(mut self, value: serde_json::Value) -> Self {
        self.response = Some(value);
        self
    }

    /// Set the `note` field (optional)
    #[must_use]
    pub fn note(mut self, value: String) -> Self {
        self.note = Some(value);
        self
    }

    /// Build the `DataSubjectRequest` entity
    ///
    /// `now` fills the time defaults no setter gave.
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build_at(self, now: DateTime<Utc>) -> Result<DataSubjectRequest, String> {
        let employee_id = self
            .employee_id
            .ok_or_else(|| "employee_id is required".to_string())?;
        let request_type = self
            .request_type
            .ok_or_else(|| "request_type is required".to_string())?;

        Ok(DataSubjectRequest {
            id: Uuid::new_v4(),
            employee_id,
            request_type,
            status: self.status.unwrap_or_default(),
            requested_at: self.requested_at.unwrap_or(now),
            fulfilled_at: self.fulfilled_at,
            response: self.response,
            note: self.note,
            metadata: AuditMetadata::default(),
        })
    }
}
