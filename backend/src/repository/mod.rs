//! Database access. Every function runs SQL from `crate::schema` and maps rows
//! to `crate::models`. Write functions accept any executor so services can
//! group several of them in one transaction (`&mut *tx`).

pub mod applications;
pub mod exams;
pub mod operations;
pub mod panel;
pub mod refs;
pub mod users;
