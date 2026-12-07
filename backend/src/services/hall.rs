//! Hall provost office: hall clearance of form fill-up applications, admit cards.

use serde_json::{json, Value};
use sqlx::PgPool;

use super::{ok_msg, refs::Refs, rules};
use crate::{
    models::*,
    repository::{self, exams as ex_repo},
    utils::{bad, forbidden, not_found, AppResult},
};

async fn hall_exam_ids(pool: &PgPool, hall: i64) -> AppResult<Vec<i64>> {
    let mut ids: Vec<i64> = repository::applications::of_hall(pool, hall).await?.iter().map(|a| a.exam_id).collect();
    ids.dedup();
    Ok(ids)
}

pub async fn applications(pool: &PgPool, hall: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let mut exams = vec![];
    for ctx in ex_repo::load_ctxs(pool, &hall_exam_ids(pool, hall).await?).await? {
        let apps: Vec<ApplicationView> = ctx
            .apps
            .iter()
            .filter(|a| ctx.student(a.student_id).map_or(false, |s| s.hall_id == hall))
            .filter_map(|a| ctx.app_view(&refs, a))
            .collect();
        exams.push(json!({ "exam_id": ctx.exam.id, "exam_title": ctx.title(), "applications": apps }));
    }
    Ok(json!({ "hall": refs.halls().iter().find(|h| h.id == hall), "exams": exams }))
}

pub async fn decide(pool: &PgPool, hall: i64, app_id: i64, status: &str) -> AppResult<Value> {
    if !matches!(status, "Pending" | "Approved" | "Rejected") {
        return bad("Invalid status");
    }
    let a = repository::applications::by_id(pool, app_id).await?.ok_or_else(|| not_found("Application"))?;
    let s = repository::operations::student(pool, a.student_id).await?.ok_or_else(|| not_found("Student"))?;
    if s.hall_id != hall {
        return Err(forbidden());
    }
    repository::applications::set_hall_status(pool, app_id, status).await?;
    Ok(ok_msg(if status == "Pending" { "Decision undone" } else { "Saved" }))
}

pub async fn approve_all(pool: &PgPool, hall: i64, exam: i64) -> AppResult<Value> {
    repository::applications::approve_all_hall_pending(pool, exam, hall).await?;
    Ok(ok_msg("All pending approved"))
}

pub async fn admit_cards(pool: &PgPool, hall: i64) -> AppResult<Value> {
    let mut rows = vec![];
    for ctx in ex_repo::load_ctxs(pool, &hall_exam_ids(pool, hall).await?).await? {
        if ctx.exam.routine_status != "Approved" {
            continue;
        }
        for a in &ctx.apps {
            if let Some(s) = ctx.student(a.student_id).filter(|s| s.hall_id == hall) {
                if rules::is_eligible(a) {
                    rows.push(json!({ "application_id": a.id, "roll": a.roll, "student_name": s.name, "exam_title": ctx.title() }));
                }
            }
        }
    }
    Ok(json!(rows))
}
