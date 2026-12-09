use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::BloodType;
use super::Gender;
use super::MaritalStatus;

/// Strongly-typed ID for `Employee`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EmployeeId(pub Uuid);

impl EmployeeId {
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

impl std::fmt::Display for EmployeeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for EmployeeId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for EmployeeId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<EmployeeId> for Uuid {
    fn from(id: EmployeeId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for EmployeeId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for EmployeeId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Employee {
    pub id: Uuid,
    pub employee_number: String,
    pub user_id: Option<Uuid>,
    pub first_name: String,
    pub last_name: Option<String>,
    pub email: Option<String>,
    pub candidate_id: Option<Uuid>,
    pub base_salary: Option<Decimal>,
    pub mobile_phone: Option<String>,
    pub phone: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: Option<NaiveDate>,
    pub gender: Option<Gender>,
    pub marital_status: Option<MaritalStatus>,
    pub blood_type: Option<BloodType>,
    pub religion_id: Option<Uuid>,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl Employee {
    /// Create a builder for `Employee`
    #[must_use]
    pub fn builder() -> EmployeeBuilder {
        <EmployeeBuilder as Default>::default()
    }

    /// Create a new `Employee` with required fields
    #[must_use]
    pub fn new(employee_number: String, first_name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            employee_number,
            user_id: None,
            first_name,
            last_name: None,
            email: None,
            candidate_id: None,
            base_salary: None,
            mobile_phone: None,
            phone: None,
            birth_place: None,
            birth_date: None,
            gender: None,
            marital_status: None,
            blood_type: None,
            religion_id: None,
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
    pub fn typed_id(&self) -> EmployeeId {
        EmployeeId(self.id)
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

    /// Set the `user_id` field (chainable)
    #[must_use]
    pub fn with_user_id(mut self, value: Uuid) -> Self {
        self.user_id = Some(value);
        self
    }

    /// Set the `last_name` field (chainable)
    #[must_use]
    pub fn with_last_name(mut self, value: String) -> Self {
        self.last_name = Some(value);
        self
    }

    /// Set the `email` field (chainable)
    #[must_use]
    pub fn with_email(mut self, value: String) -> Self {
        self.email = Some(value);
        self
    }

    /// Set the `candidate_id` field (chainable)
    #[must_use]
    pub fn with_candidate_id(mut self, value: Uuid) -> Self {
        self.candidate_id = Some(value);
        self
    }

    /// Set the `base_salary` field (chainable)
    #[must_use]
    pub fn with_base_salary(mut self, value: Decimal) -> Self {
        self.base_salary = Some(value);
        self
    }

    /// Set the `mobile_phone` field (chainable)
    #[must_use]
    pub fn with_mobile_phone(mut self, value: String) -> Self {
        self.mobile_phone = Some(value);
        self
    }

    /// Set the `phone` field (chainable)
    #[must_use]
    pub fn with_phone(mut self, value: String) -> Self {
        self.phone = Some(value);
        self
    }

    /// Set the `birth_place` field (chainable)
    #[must_use]
    pub fn with_birth_place(mut self, value: String) -> Self {
        self.birth_place = Some(value);
        self
    }

    /// Set the `birth_date` field (chainable)
    #[must_use]
    pub fn with_birth_date(mut self, value: NaiveDate) -> Self {
        self.birth_date = Some(value);
        self
    }

    /// Set the `gender` field (chainable)
    #[must_use]
    pub fn with_gender(mut self, value: Gender) -> Self {
        self.gender = Some(value);
        self
    }

    /// Set the `marital_status` field (chainable)
    #[must_use]
    pub fn with_marital_status(mut self, value: MaritalStatus) -> Self {
        self.marital_status = Some(value);
        self
    }

    /// Set the `blood_type` field (chainable)
    #[must_use]
    pub fn with_blood_type(mut self, value: BloodType) -> Self {
        self.blood_type = Some(value);
        self
    }

    /// Set the `religion_id` field (chainable)
    #[must_use]
    pub fn with_religion_id(mut self, value: Uuid) -> Self {
        self.religion_id = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "employee_number" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.employee_number = v;
                    }
                }
                "user_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.user_id = v;
                    }
                }
                "first_name" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.first_name = v;
                    }
                }
                "last_name" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.last_name = v;
                    }
                }
                "email" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.email = v;
                    }
                }
                "candidate_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.candidate_id = v;
                    }
                }
                "base_salary" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.base_salary = v;
                    }
                }
                "mobile_phone" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.mobile_phone = v;
                    }
                }
                "phone" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.phone = v;
                    }
                }
                "birth_place" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.birth_place = v;
                    }
                }
                "birth_date" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.birth_date = v;
                    }
                }
                "gender" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.gender = v;
                    }
                }
                "marital_status" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.marital_status = v;
                    }
                }
                "blood_type" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.blood_type = v;
                    }
                }
                "religion_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.religion_id = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for Employee {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "Employee"
    }
}

impl backbone_core::PersistentEntity for Employee {
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[backbone_core::Reference::new(
            "religion_id",
            "employee.religions",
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

impl backbone_orm::EntityRepoMeta for Employee {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("user_id".to_string(), "uuid".to_string());
        m.insert("candidate_id".to_string(), "uuid".to_string());
        m.insert("religion_id".to_string(), "uuid".to_string());
        m.insert("gender".to_string(), "gender".to_string());
        m.insert("marital_status".to_string(), "marital_status".to_string());
        m.insert("blood_type".to_string(), "blood_type".to_string());
        m.insert("birth_date".to_string(), "date".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["employee_number", "first_name", "last_name", "email"]
    }
    fn field_permissions() -> &'static [(&'static str, &'static str)] {
        &[
            ("baseSalary", "employee:read_confidential"),
            ("mobilePhone", "employee:read_confidential"),
            ("birthDate", "employee:read_confidential"),
        ]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("religion", "religions", "religionId")]
    }
}

/// Builder for the `Employee` entity
///
/// Provides a fluent API for constructing `Employee` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct EmployeeBuilder {
    employee_number: Option<String>,
    user_id: Option<Uuid>,
    first_name: Option<String>,
    last_name: Option<String>,
    email: Option<String>,
    candidate_id: Option<Uuid>,
    base_salary: Option<Decimal>,
    mobile_phone: Option<String>,
    phone: Option<String>,
    birth_place: Option<String>,
    birth_date: Option<NaiveDate>,
    gender: Option<Gender>,
    marital_status: Option<MaritalStatus>,
    blood_type: Option<BloodType>,
    religion_id: Option<Uuid>,
}

impl EmployeeBuilder {
    /// Set the `employee_number` field (required)
    #[must_use]
    pub fn employee_number(mut self, value: String) -> Self {
        self.employee_number = Some(value);
        self
    }

    /// Set the `user_id` field (optional)
    #[must_use]
    pub fn user_id(mut self, value: Uuid) -> Self {
        self.user_id = Some(value);
        self
    }

    /// Set the `first_name` field (required)
    #[must_use]
    pub fn first_name(mut self, value: String) -> Self {
        self.first_name = Some(value);
        self
    }

    /// Set the `last_name` field (optional)
    #[must_use]
    pub fn last_name(mut self, value: String) -> Self {
        self.last_name = Some(value);
        self
    }

    /// Set the `email` field (optional)
    #[must_use]
    pub fn email(mut self, value: String) -> Self {
        self.email = Some(value);
        self
    }

    /// Set the `candidate_id` field (optional)
    #[must_use]
    pub fn candidate_id(mut self, value: Uuid) -> Self {
        self.candidate_id = Some(value);
        self
    }

    /// Set the `base_salary` field (optional)
    #[must_use]
    pub fn base_salary(mut self, value: Decimal) -> Self {
        self.base_salary = Some(value);
        self
    }

    /// Set the `mobile_phone` field (optional)
    #[must_use]
    pub fn mobile_phone(mut self, value: String) -> Self {
        self.mobile_phone = Some(value);
        self
    }

    /// Set the `phone` field (optional)
    #[must_use]
    pub fn phone(mut self, value: String) -> Self {
        self.phone = Some(value);
        self
    }

    /// Set the `birth_place` field (optional)
    #[must_use]
    pub fn birth_place(mut self, value: String) -> Self {
        self.birth_place = Some(value);
        self
    }

    /// Set the `birth_date` field (optional)
    #[must_use]
    pub fn birth_date(mut self, value: NaiveDate) -> Self {
        self.birth_date = Some(value);
        self
    }

    /// Set the `gender` field (optional)
    #[must_use]
    pub fn gender(mut self, value: Gender) -> Self {
        self.gender = Some(value);
        self
    }

    /// Set the `marital_status` field (optional)
    #[must_use]
    pub fn marital_status(mut self, value: MaritalStatus) -> Self {
        self.marital_status = Some(value);
        self
    }

    /// Set the `blood_type` field (optional)
    #[must_use]
    pub fn blood_type(mut self, value: BloodType) -> Self {
        self.blood_type = Some(value);
        self
    }

    /// Set the `religion_id` field (optional)
    #[must_use]
    pub fn religion_id(mut self, value: Uuid) -> Self {
        self.religion_id = Some(value);
        self
    }

    /// Build the `Employee` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<Employee, String> {
        let employee_number = self
            .employee_number
            .ok_or_else(|| "employee_number is required".to_string())?;
        let first_name = self
            .first_name
            .ok_or_else(|| "first_name is required".to_string())?;

        Ok(Employee {
            id: Uuid::new_v4(),
            employee_number,
            user_id: self.user_id,
            first_name,
            last_name: self.last_name,
            email: self.email,
            candidate_id: self.candidate_id,
            base_salary: self.base_salary,
            mobile_phone: self.mobile_phone,
            phone: self.phone,
            birth_place: self.birth_place,
            birth_date: self.birth_date,
            gender: self.gender,
            marital_status: self.marital_status,
            blood_type: self.blood_type,
            religion_id: self.religion_id,
            metadata: AuditMetadata::default(),
        })
    }
}
