//! SQL text used by the repository layer (runtime-checked sqlx queries).
//! Keeping SQL here makes every statement the API can run easy to review.

pub mod admin;
pub mod applications;
pub mod exams;
pub mod operations;
pub mod panel;
pub mod refs;
pub mod users;
