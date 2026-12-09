use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::IdentityType;

/// Strongly-typed ID for `EmployeeIdentity`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EmployeeIdentityId(pub Uuid);

impl EmployeeIdentityId {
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

impl std::fmt::Display for EmployeeIdentityId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for EmployeeIdentityId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for EmployeeIdentityId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<EmployeeIdentityId> for Uuid {
    fn from(id: EmployeeIdentityId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for EmployeeIdentityId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for EmployeeIdentityId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmployeeIdentity {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub identity_type: IdentityType,
    pub identity_number: String,
    pub identity_expiry_date: Option<NaiveDate>,
    pub is_permanent: bool,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl EmployeeIdentity {
    /// Create a builder for `EmployeeIdentity`
    #[must_use]
    pub fn builder() -> EmployeeIdentityBuilder {
        <EmployeeIdentityBuilder as Default>::default()
    }

    /// Create a new `EmployeeIdentity` with required fields
    #[must_use]
    pub fn new(
        employee_id: Uuid,
        identity_type: IdentityType,
        identity_number: String,
        is_permanent: bool,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            employee_id,
            identity_type,
            identity_number,
            identity_expiry_date: None,
            is_permanent,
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
    pub fn typed_id(&self) -> EmployeeIdentityId {
        EmployeeIdentityId(self.id)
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

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `identity_expiry_date` field (chainable)
    #[must_use]
    pub fn with_identity_expiry_date(mut self, value: NaiveDate) -> Self {
        self.identity_expiry_date = Some(value);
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
                "identity_type" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.identity_type = v;
                    }
                }
                "identity_number" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.identity_number = v;
                    }
                }
                "identity_expiry_date" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.identity_expiry_date = v;
                    }
                }
                "is_permanent" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.is_permanent = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for EmployeeIdentity {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "EmployeeIdentity"
    }
}

impl backbone_core::PersistentEntity for EmployeeIdentity {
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

impl backbone_orm::EntityRepoMeta for EmployeeIdentity {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("employee_id".to_string(), "uuid".to_string());
        m.insert("identity_type".to_string(), "identity_type".to_string());
        m.insert("identity_expiry_date".to_string(), "date".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["identity_number"]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("employee", "employees", "employeeId")]
    }
}

/// Builder for the `EmployeeIdentity` entity
///
/// Provides a fluent API for constructing `EmployeeIdentity` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct EmployeeIdentityBuilder {
    employee_id: Option<Uuid>,
    identity_type: Option<IdentityType>,
    identity_number: Option<String>,
    identity_expiry_date: Option<NaiveDate>,
    is_permanent: Option<bool>,
}

impl EmployeeIdentityBuilder {
    /// Set the `employee_id` field (required)
    #[must_use]
    pub fn employee_id(mut self, value: Uuid) -> Self {
        self.employee_id = Some(value);
        self
    }

    /// Set the `identity_type` field (required)
    #[must_use]
    pub fn identity_type(mut self, value: IdentityType) -> Self {
        self.identity_type = Some(value);
        self
    }

    /// Set the `identity_number` field (required)
    #[must_use]
    pub fn identity_number(mut self, value: String) -> Self {
        self.identity_number = Some(value);
        self
    }

    /// Set the `identity_expiry_date` field (optional)
    #[must_use]
    pub fn identity_expiry_date(mut self, value: NaiveDate) -> Self {
        self.identity_expiry_date = Some(value);
        self
    }

    /// Set the `is_permanent` field (default: `false`)
    #[must_use]
    pub fn is_permanent(mut self, value: bool) -> Self {
        self.is_permanent = Some(value);
        self
    }

    /// Build the `EmployeeIdentity` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<EmployeeIdentity, String> {
        let employee_id = self
            .employee_id
            .ok_or_else(|| "employee_id is required".to_string())?;
        let identity_type = self
            .identity_type
            .ok_or_else(|| "identity_type is required".to_string())?;
        let identity_number = self
            .identity_number
            .ok_or_else(|| "identity_number is required".to_string())?;

        Ok(EmployeeIdentity {
            id: Uuid::new_v4(),
            employee_id,
            identity_type,
            identity_number,
            identity_expiry_date: self.identity_expiry_date,
            is_permanent: self.is_permanent.unwrap_or(false),
            metadata: AuditMetadata::default(),
        })
    }
}
