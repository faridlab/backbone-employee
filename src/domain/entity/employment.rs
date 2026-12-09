use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::EmploymentState;
use super::EmploymentStatus;

/// Strongly-typed ID for `Employment`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EmploymentId(pub Uuid);

impl EmploymentId {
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

impl std::fmt::Display for EmploymentId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for EmploymentId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for EmploymentId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<EmploymentId> for Uuid {
    fn from(id: EmploymentId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for EmploymentId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for EmploymentId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Employment {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub employment_status: EmploymentStatus,
    pub contracted_hours_per_week: Decimal,
    pub punch_required: bool,
    pub join_date: NaiveDate,
    pub end_join_date: Option<NaiveDate>,
    pub department_id: Option<Uuid>,
    pub level_id: Option<Uuid>,
    pub position_id: Option<Uuid>,
    pub direct_manager_id: Option<Uuid>,
    pub status: EmploymentState,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl Employment {
    /// Create a builder for `Employment`
    #[must_use]
    pub fn builder() -> EmploymentBuilder {
        <EmploymentBuilder as Default>::default()
    }

    /// Create a new `Employment` with required fields
    #[must_use]
    pub fn new(
        employee_id: Uuid,
        employment_status: EmploymentStatus,
        contracted_hours_per_week: Decimal,
        punch_required: bool,
        join_date: NaiveDate,
        status: EmploymentState,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            employee_id,
            employment_status,
            contracted_hours_per_week,
            punch_required,
            join_date,
            end_join_date: None,
            department_id: None,
            level_id: None,
            position_id: None,
            direct_manager_id: None,
            status,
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
    pub fn typed_id(&self) -> EmploymentId {
        EmploymentId(self.id)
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
    pub fn status(&self) -> &EmploymentState {
        &self.status
    }

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `end_join_date` field (chainable)
    #[must_use]
    pub fn with_end_join_date(mut self, value: NaiveDate) -> Self {
        self.end_join_date = Some(value);
        self
    }

    /// Set the `department_id` field (chainable)
    #[must_use]
    pub fn with_department_id(mut self, value: Uuid) -> Self {
        self.department_id = Some(value);
        self
    }

    /// Set the `level_id` field (chainable)
    #[must_use]
    pub fn with_level_id(mut self, value: Uuid) -> Self {
        self.level_id = Some(value);
        self
    }

    /// Set the `position_id` field (chainable)
    #[must_use]
    pub fn with_position_id(mut self, value: Uuid) -> Self {
        self.position_id = Some(value);
        self
    }

    /// Set the `direct_manager_id` field (chainable)
    #[must_use]
    pub fn with_direct_manager_id(mut self, value: Uuid) -> Self {
        self.direct_manager_id = Some(value);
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
                "employment_status" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.employment_status = v;
                    }
                }
                "contracted_hours_per_week" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.contracted_hours_per_week = v;
                    }
                }
                "punch_required" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.punch_required = v;
                    }
                }
                "join_date" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.join_date = v;
                    }
                }
                "end_join_date" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.end_join_date = v;
                    }
                }
                "department_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.department_id = v;
                    }
                }
                "level_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.level_id = v;
                    }
                }
                "position_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.position_id = v;
                    }
                }
                "direct_manager_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.direct_manager_id = v;
                    }
                }
                "status" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.status = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for Employment {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "Employment"
    }
}

impl backbone_core::PersistentEntity for Employment {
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

impl backbone_orm::EntityRepoMeta for Employment {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("employee_id".to_string(), "uuid".to_string());
        m.insert("department_id".to_string(), "uuid".to_string());
        m.insert("level_id".to_string(), "uuid".to_string());
        m.insert("position_id".to_string(), "uuid".to_string());
        m.insert("direct_manager_id".to_string(), "uuid".to_string());
        m.insert(
            "employment_status".to_string(),
            "employment_status".to_string(),
        );
        m.insert("status".to_string(), "employment_state".to_string());
        m.insert("join_date".to_string(), "date".to_string());
        m.insert("end_join_date".to_string(), "date".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &[]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("employee", "employees", "employeeId")]
    }
}

/// Builder for the `Employment` entity
///
/// Provides a fluent API for constructing `Employment` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct EmploymentBuilder {
    employee_id: Option<Uuid>,
    employment_status: Option<EmploymentStatus>,
    contracted_hours_per_week: Option<Decimal>,
    punch_required: Option<bool>,
    join_date: Option<NaiveDate>,
    end_join_date: Option<NaiveDate>,
    department_id: Option<Uuid>,
    level_id: Option<Uuid>,
    position_id: Option<Uuid>,
    direct_manager_id: Option<Uuid>,
    status: Option<EmploymentState>,
}

impl EmploymentBuilder {
    /// Set the `employee_id` field (required)
    #[must_use]
    pub fn employee_id(mut self, value: Uuid) -> Self {
        self.employee_id = Some(value);
        self
    }

    /// Set the `employment_status` field (default: `EmploymentStatus::default()`)
    #[must_use]
    pub fn employment_status(mut self, value: EmploymentStatus) -> Self {
        self.employment_status = Some(value);
        self
    }

    /// Set the `contracted_hours_per_week` field (default: `Decimal::from(40)`)
    #[must_use]
    pub fn contracted_hours_per_week(mut self, value: Decimal) -> Self {
        self.contracted_hours_per_week = Some(value);
        self
    }

    /// Set the `punch_required` field (default: `true`)
    #[must_use]
    pub fn punch_required(mut self, value: bool) -> Self {
        self.punch_required = Some(value);
        self
    }

    /// Set the `join_date` field (required)
    #[must_use]
    pub fn join_date(mut self, value: NaiveDate) -> Self {
        self.join_date = Some(value);
        self
    }

    /// Set the `end_join_date` field (optional)
    #[must_use]
    pub fn end_join_date(mut self, value: NaiveDate) -> Self {
        self.end_join_date = Some(value);
        self
    }

    /// Set the `department_id` field (optional)
    #[must_use]
    pub fn department_id(mut self, value: Uuid) -> Self {
        self.department_id = Some(value);
        self
    }

    /// Set the `level_id` field (optional)
    #[must_use]
    pub fn level_id(mut self, value: Uuid) -> Self {
        self.level_id = Some(value);
        self
    }

    /// Set the `position_id` field (optional)
    #[must_use]
    pub fn position_id(mut self, value: Uuid) -> Self {
        self.position_id = Some(value);
        self
    }

    /// Set the `direct_manager_id` field (optional)
    #[must_use]
    pub fn direct_manager_id(mut self, value: Uuid) -> Self {
        self.direct_manager_id = Some(value);
        self
    }

    /// Set the `status` field (default: `EmploymentState::default()`)
    #[must_use]
    pub fn status(mut self, value: EmploymentState) -> Self {
        self.status = Some(value);
        self
    }

    /// Build the `Employment` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<Employment, String> {
        let employee_id = self
            .employee_id
            .ok_or_else(|| "employee_id is required".to_string())?;
        let join_date = self
            .join_date
            .ok_or_else(|| "join_date is required".to_string())?;

        Ok(Employment {
            id: Uuid::new_v4(),
            employee_id,
            employment_status: self.employment_status.unwrap_or_default(),
            contracted_hours_per_week: self.contracted_hours_per_week.unwrap_or(Decimal::from(40)),
            punch_required: self.punch_required.unwrap_or(true),
            join_date,
            end_join_date: self.end_join_date,
            department_id: self.department_id,
            level_id: self.level_id,
            position_id: self.position_id,
            direct_manager_id: self.direct_manager_id,
            status: self.status.unwrap_or_default(),
            metadata: AuditMetadata::default(),
        })
    }
}
