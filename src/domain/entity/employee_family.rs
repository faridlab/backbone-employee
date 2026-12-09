use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::FamilyRelationship;

/// Strongly-typed ID for `EmployeeFamily`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EmployeeFamilyId(pub Uuid);

impl EmployeeFamilyId {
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

impl std::fmt::Display for EmployeeFamilyId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for EmployeeFamilyId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for EmployeeFamilyId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<EmployeeFamilyId> for Uuid {
    fn from(id: EmployeeFamilyId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for EmployeeFamilyId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for EmployeeFamilyId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmployeeFamily {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub name: String,
    pub relationship: FamilyRelationship,
    pub birth_date: Option<NaiveDate>,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl EmployeeFamily {
    /// Create a builder for `EmployeeFamily`
    #[must_use]
    pub fn builder() -> EmployeeFamilyBuilder {
        <EmployeeFamilyBuilder as Default>::default()
    }

    /// Create a new `EmployeeFamily` with required fields
    #[must_use]
    pub fn new(employee_id: Uuid, name: String, relationship: FamilyRelationship) -> Self {
        Self {
            id: Uuid::new_v4(),
            employee_id,
            name,
            relationship,
            birth_date: None,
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
    pub fn typed_id(&self) -> EmployeeFamilyId {
        EmployeeFamilyId(self.id)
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

    /// Set the `birth_date` field (chainable)
    #[must_use]
    pub fn with_birth_date(mut self, value: NaiveDate) -> Self {
        self.birth_date = Some(value);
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
                "name" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.name = v;
                    }
                }
                "relationship" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.relationship = v;
                    }
                }
                "birth_date" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.birth_date = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for EmployeeFamily {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "EmployeeFamily"
    }
}

impl backbone_core::PersistentEntity for EmployeeFamily {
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

impl backbone_orm::EntityRepoMeta for EmployeeFamily {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("employee_id".to_string(), "uuid".to_string());
        m.insert(
            "relationship".to_string(),
            "family_relationship".to_string(),
        );
        m.insert("birth_date".to_string(), "date".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["name"]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("employee", "employees", "employeeId")]
    }
}

/// Builder for the `EmployeeFamily` entity
///
/// Provides a fluent API for constructing `EmployeeFamily` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct EmployeeFamilyBuilder {
    employee_id: Option<Uuid>,
    name: Option<String>,
    relationship: Option<FamilyRelationship>,
    birth_date: Option<NaiveDate>,
}

impl EmployeeFamilyBuilder {
    /// Set the `employee_id` field (required)
    #[must_use]
    pub fn employee_id(mut self, value: Uuid) -> Self {
        self.employee_id = Some(value);
        self
    }

    /// Set the `name` field (required)
    #[must_use]
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    /// Set the `relationship` field (required)
    #[must_use]
    pub fn relationship(mut self, value: FamilyRelationship) -> Self {
        self.relationship = Some(value);
        self
    }

    /// Set the `birth_date` field (optional)
    #[must_use]
    pub fn birth_date(mut self, value: NaiveDate) -> Self {
        self.birth_date = Some(value);
        self
    }

    /// Build the `EmployeeFamily` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<EmployeeFamily, String> {
        let employee_id = self
            .employee_id
            .ok_or_else(|| "employee_id is required".to_string())?;
        let name = self.name.ok_or_else(|| "name is required".to_string())?;
        let relationship = self
            .relationship
            .ok_or_else(|| "relationship is required".to_string())?;

        Ok(EmployeeFamily {
            id: Uuid::new_v4(),
            employee_id,
            name,
            relationship,
            birth_date: self.birth_date,
            metadata: AuditMetadata::default(),
        })
    }
}
