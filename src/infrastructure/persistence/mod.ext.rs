// This directory's extension (hand-written; ADR-0031). The generated mod.rs (lib.rs for
// src/) pulls it in with include!, so its lines resolve against this directory.

pub mod employee_public_repository;
pub use employee_public_repository::{EmployeePublicRepository, EmployeePublicRow};

// The hand-owned CRUD repositories: the generated index declares nothing for a user_owned file.
mod employee_family_repository;
mod employee_tax_repository;
pub use employee_family_repository::EmployeeFamilyRepository;
pub use employee_tax_repository::EmployeeTaxRepository;
