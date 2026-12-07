//! Views shared by several roles: reference data, process tracker, tabulation
//! sheet, routine document, admit card, panel member lists, committee view.

use serde_json::{json, Value};
use sqlx::PgPool;

use super::{refs::Refs, rules};
use crate::{
    models::*,
    repository,
    utils::{forbidden, label, not_found, today, AppResult},
};

pub async fn refs(pool: &PgPool) -> AppResult<Value> {
    let r = Refs::load(pool).await?;
    Ok(json!({
        "faculties": r.faculties(), "departments": r.departments(), "halls": r.halls(), "teachers": r.teachers(),
    }))
}

pub async fn summaries(pool: &PgPool, refs: &Refs, ids: &[i64]) -> AppResult<Vec<ExamSummary>> {
    let t = today();
    Ok(repository::exams::load_ctxs(pool, ids).await?.iter().map(|c| c.summary(refs, t)).collect())
}

/// Process tracker – every exam with its progress and next step.
pub async fn flow_list(pool: &PgPool) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ids = repository::exams::all_ids(pool).await?;
    Ok(json!(summaries(pool, &refs, &ids).await?))
}

pub async fn flow_detail(pool: &PgPool, user: &CurrentUser, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = repository::exams::load_ctx(pool, id).await?;
    let can_tab = ctx.exam.template_status == "Completed" && !matches!(user.role.as_str(), "student" | "hall");
    Ok(json!({ "exam": ctx.summary(&refs, today()), "log": ctx.logs, "can_view_tabsheet": can_tab }))
}

/// Who may open an exam's tabulation sheet / routine.
fn can_view_exam(user: &CurrentUser, ctx: &ExamCtx) -> bool {
    match user.role.as_str() {
        "eco" => true,
        "department" => user.department_id == Some(ctx.dept.id),
        "dean" => user.faculty_id == Some(ctx.dept.faculty_id),
        "teacher" => user.teacher_id.map_or(false, |t| ctx.is_member(t)),
        _ => false,
    }
}

pub async fn tabsheet(pool: &PgPool, user: &CurrentUser, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = repository::exams::load_ctx(pool, id).await?;
    if !can_view_exam(user, &ctx) {
        return Err(forbidden());
    }
    Ok(json!({ "exam": ctx.summary(&refs, today()), "sheet": ctx.tab_sheet(&refs) }))
}

pub fn routine_rows(ctx: &ExamCtx) -> Vec<Value> {
    ctx.routine_sorted()
        .into_iter()
        .map(|(r, c)| {
            json!({
                "course_id": c.id, "course_code": c.code, "course_title": c.title,
                "date": r.exam_date, "weekday": r.exam_date.format("%A").to_string(),
                "time": r.start_time, "duration": r.duration_hours,
            })
        })
        .collect()
}

pub async fn routine_doc(pool: &PgPool, user: &CurrentUser, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = repository::exams::load_ctx(pool, id).await?;
    if !can_view_exam(user, &ctx) {
        return Err(forbidden());
    }
    Ok(json!({ "exam": ctx.summary(&refs, today()), "rows": routine_rows(&ctx), "venue": ctx.exam.venue }))
}

/// Admit card: eligible student of an exam whose routine is approved.
pub async fn admit_card(pool: &PgPool, user: &CurrentUser, app_id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let app = repository::applications::by_id(pool, app_id).await?.ok_or_else(|| not_found("Application"))?;
    let ctx = repository::exams::load_ctx(pool, app.exam_id).await?;
    let s = ctx.student(app.student_id).ok_or_else(|| not_found("Student"))?;
    let allowed = match user.role.as_str() {
        "eco" => true,
        "hall" => user.hall_id == Some(s.hall_id),
        "student" => user.student_id == Some(s.id),
        _ => false,
    };
    if !allowed {
        return Err(forbidden());
    }
    if !(rules::is_eligible(&app) && ctx.exam.routine_status == "Approved") {
        return crate::utils::bad("The admit card is available once the student is eligible and the routine is approved");
    }
    Ok(json!({
        "exam_title": ctx.title(), "roll": app.roll, "name": s.name, "registration_no": s.registration_no,
        "department": ctx.dept.name, "hall": refs.hall_name(s.hall_id), "status": label(&app.dept_status),
        "venue": ctx.exam.venue, "routine": routine_rows(&ctx),
    }))
}

/// Panel members of a session for some departments (Dean / ECO modal, print list).
pub async fn panel_members(pool: &PgPool, user: &CurrentUser, sid: i64, q: &PanelMembersQuery) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let session = repository::panel::session(pool, sid).await?.ok_or_else(|| not_found("Panel session"))?;
    let depts: Vec<i64> = match (q.department_id, q.faculty_id) {
        (Some(d), _) => vec![d],
        (None, Some(f)) => refs.dept_ids_of_faculty(f),
        _ => refs.departments().iter().map(|d| d.id).collect(),
    };
    let ok = match user.role.as_str() {
        "eco" => true,
        "dean" => {
            let mine = refs.dept_ids_of_faculty(user.faculty_id.unwrap_or_default());
            depts.iter().all(|d| mine.contains(d))
        }
        "department" => depts.iter().all(|d| Some(*d) == user.department_id),
        _ => false,
    };
    if !ok {
        return Err(forbidden());
    }
    let members: Vec<Value> = repository::panel::members_of_session(pool, sid)
        .await?
        .into_iter()
        .filter(|m| depts.contains(&m.department_id))
        .map(|m| json!({ "id": m.id, "department_code": refs.dept_code(m.department_id), "teacher_id": m.teacher_id, "member_type": m.member_type }))
        .collect();
    Ok(json!({ "session": session, "members": members }))
}

/// Committee members + approval trail (Dean, ECO and Department pages).
pub async fn committee_view(pool: &PgPool, user: &CurrentUser, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = repository::exams::load_ctx(pool, id).await?;
    let ok = match user.role.as_str() {
        "eco" => true,
        "dean" => user.faculty_id == Some(ctx.dept.faculty_id),
        "department" => user.department_id == Some(ctx.dept.id),
        _ => false,
    };
    if !ok {
        return Err(forbidden());
    }
    Ok(json!({ "exam": ctx.summary(&refs, today()), "members": sorted_members(&ctx), "log": ctx.logs }))
}

/// committee members ordered by role (Chairman, Member, External, Tabulator)
pub fn sorted_members(ctx: &ExamCtx) -> Vec<CommitteeMember> {
    let mut m = ctx.committee.clone();
    m.sort_by_key(|x| x.member_type);
    m
}
