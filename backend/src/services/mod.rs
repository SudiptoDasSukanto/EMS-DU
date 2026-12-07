//! Business logic. One module per role, plus shared rules.
//! Every function checks the caller's role/ownership and the workflow state
//! before changing anything, so the API enforces the same flow as the UI.

pub mod auth;
pub mod common;
pub mod dean;
pub mod department;
pub mod eco;
pub mod exam_ctx;
pub mod hall;
pub mod refs;
pub mod rules;
pub mod student;
pub mod teacher;

use serde_json::{json, Value};
use sqlx::PgPool;

use crate::{
    models::CurrentUser,
    repository,
    utils::{today, AppResult},
};

/// Appends an entry to the exam's activity log, signed by the current user.
pub async fn log_action(pool: &PgPool, exam: i64, user: &CurrentUser, action: &str) -> AppResult<()> {
    repository::exams::add_log(pool, exam, today(), &user.display_name, action).await
}

/// Standard success body: `{ "ok": true, "message": "..." }`
pub fn ok_msg(msg: &str) -> Value {
    json!({ "ok": true, "message": msg })
}

/// 95 → "95", 95.5 → "95.5"
pub fn num_str(x: f64) -> String {
    if x.fract() == 0.0 {
        format!("{}", x as i64)
    } else {
        format!("{}", x)
    }
}
