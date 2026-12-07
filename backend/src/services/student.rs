//! Student: exam status, form fill-up, admit card, result.

use serde_json::{json, Value};
use sqlx::PgPool;

use super::{ok_msg, refs::Refs, rules};
use crate::{
    repository::{self, exams as ex_repo},
    utils::{bad, forbidden, not_found, today, AppResult},
};

pub async fn dashboard(pool: &PgPool, student: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let s = repository::operations::student(pool, student).await?.ok_or_else(|| not_found("Student"))?;
    let op = repository::operations::by_id(pool, s.operation_id).await?.ok_or_else(|| not_found("Academic operation"))?;
    let base = json!({ "student": s, "hall_name": refs.hall_name(s.hall_id), "program": op.program });
    let Some(eid) = ex_repo::id_of_operation(pool, op.id).await? else {
        return Ok(json!({ "profile": base, "exam": null }));
    };
    let ctx = ex_repo::load_ctx(pool, eid).await?;
    let a = ctx.apps.iter().find(|a| a.student_id == s.id);
    let open = ctx.ff_window_open(today());
    Ok(json!({
        "profile": base,
        "exam": ctx.summary(&refs, today()),
        "application": a,
        "eligible": a.map_or(false, rules::is_eligible),
        "can_apply": a.is_none() && open,
        "window_closed": a.is_none() && ctx.exam.ff_status == "Approved" && !open,
        "admit_card": a.map_or(false, |a| rules::is_eligible(a) && ctx.exam.routine_status == "Approved"),
        "result": a.is_some() && ctx.exam.result_status == "Published",
    }))
}

async fn apply_ctx(pool: &PgPool, student: i64, exam: i64) -> AppResult<(crate::models::Student, crate::models::ExamCtx)> {
    let s = repository::operations::student(pool, student).await?.ok_or_else(|| not_found("Student"))?;
    let ctx = ex_repo::load_ctx(pool, exam).await?;
    if ctx.op.id != s.operation_id {
        return Err(forbidden());
    }
    if ctx.apps.iter().any(|a| a.student_id == s.id) {
        return bad("You have already applied");
    }
    if !ctx.ff_window_open(today()) {
        return bad("The form fill-up window is not open");
    }
    Ok((s, ctx))
}

pub async fn apply_form(pool: &PgPool, student: i64, exam: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let (s, ctx) = apply_ctx(pool, student, exam).await?;
    Ok(json!({
        "exam_title": ctx.title(), "student": s, "hall_name": refs.hall_name(s.hall_id),
        "courses": ctx.courses, "fee": rules::exam_fee(ctx.courses.len()),
    }))
}

pub async fn apply(pool: &PgPool, student: i64, exam: i64) -> AppResult<Value> {
    let (s, ctx) = apply_ctx(pool, student, exam).await?;
    repository::applications::insert(pool, ctx.exam.id, s.id, today()).await?;
    Ok(ok_msg("Form submitted – waiting for department and hall"))
}

pub async fn result(pool: &PgPool, student: i64, exam: i64) -> AppResult<Value> {
    let ctx = ex_repo::load_ctx(pool, exam).await?;
    if ctx.exam.result_status != "Published" {
        return Err(not_found("Result"));
    }
    let s = ctx.student(student).ok_or_else(forbidden)?;
    let (rows, _) = ctx.tabulate();
    let r = rows.into_iter().find(|r| r.student_id == student).ok_or_else(|| not_found("Result"))?;
    let courses: Vec<Value> = ctx
        .courses
        .iter()
        .zip(r.cells.iter())
        .map(|(c, x)| json!({ "code": c.code, "title": c.title, "credit": c.credit, "letter": x.letter, "gp": x.gp }))
        .collect();
    Ok(json!({ "exam_title": ctx.title(), "roll": r.roll, "name": s.name, "gpa": r.gpa, "courses": courses }))
}
