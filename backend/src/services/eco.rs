//! Exam Controller Office: panel sessions, final committee approval, routines,
//! form fill-up window, fines, attendance/roll sheets, result publication.

use serde_json::{json, Value};
use sqlx::PgPool;

use super::{common, log_action, ok_msg, refs::Refs};
use crate::{
    models::*,
    repository::{self, exams as ex_repo, panel as panel_repo},
    utils::{bad, fmt_date, label, not_found, parse_date, required, today, AppResult},
};

async fn all_summaries(pool: &PgPool, refs: &Refs) -> AppResult<Vec<ExamSummary>> {
    let ids = ex_repo::all_ids(pool).await?;
    common::summaries(pool, refs, &ids).await
}

pub async fn dashboard(pool: &PgPool) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let exams = all_summaries(pool, &refs).await?;
    let panels = panel_repo::faculty_rows(pool).await?.iter().filter(|p| p.dean_status == "Forwarded" && p.eco_status == "Pending").count();
    let mut fees = 0;
    for id in ex_repo::ids_with_applications(pool).await? {
        fees += repository::applications::of_exam(pool, id)
            .await?
            .iter()
            .filter(|a| a.fee_status == "Due" && a.hall_status == "Approved")
            .count();
    }
    let c = |f: &dyn Fn(&ExamSummary) -> bool| exams.iter().filter(|e| f(e)).count();
    Ok(json!({
        "panels_to_approve": panels,
        "committees_to_approve": c(&|e| e.committee_status == "AC_Approved"),
        "routines_to_approve": c(&|e| e.routine_status == "Approval_Pending"),
        "ff_to_open": c(&|e| e.ff_status == "Initiated"),
        "fines_due": fees,
        "results_to_publish": c(&|e| e.result_status == "Tabulated"),
        "exams": exams,
    }))
}

// ------------------------------------------------------------------ examiner panel

pub async fn panel(pool: &PgPool) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let counts = panel_repo::member_counts(pool).await?;
    let frows = panel_repo::faculty_rows(pool).await?;
    let drows = panel_repo::department_rows(pool).await?;
    let mut out = vec![];
    for s in panel_repo::sessions(pool).await? {
        let faculties: Vec<Value> = frows
            .iter()
            .filter(|p| p.session_id == s.id)
            .map(|pf| {
                let depts: Vec<&PanelDepartment> = drows
                    .iter()
                    .filter(|p| p.session_id == s.id && refs.dept(p.department_id).map(|d| d.faculty_id) == Some(pf.faculty_id))
                    .collect();
                let n: i64 = depts.iter().map(|p| counts.get(&(s.id, p.department_id)).copied().unwrap_or(0)).sum();
                json!({
                    "row": pf,
                    "faculty": refs.faculty(pf.faculty_id),
                    "department_statuses": depts.iter().map(|p| json!({ "code": refs.dept_code(p.department_id), "status": p.status })).collect::<Vec<_>>(),
                    "members": n,
                })
            })
            .collect();
        out.push(json!({ "session": s, "faculties": faculties }));
    }
    Ok(json!(out))
}

pub async fn create_session(pool: &PgPool, r: &NewSessionReq) -> AppResult<Value> {
    let start = parse_date(&r.start_date, "Effective from")?;
    if panel_repo::year_exists(pool, r.year).await? {
        return bad("A session for that year already exists");
    }
    if chrono::Datelike::year(&start) < r.year - 1 {
        return bad("Effective date is too early for this session year");
    }
    let mut tx = pool.begin().await?;
    if r.active {
        panel_repo::deactivate_all(&mut *tx).await?;
    }
    let id = panel_repo::insert_session(&mut *tx, r.year, start, r.active).await?;
    panel_repo::insert_faculty_rows(&mut *tx, id).await?;
    panel_repo::insert_department_rows(&mut *tx, id).await?;
    tx.commit().await?;
    Ok(ok_msg("Session created – departments can now add members"))
}

pub async fn approve_faculty_panel(pool: &PgPool, id: i64) -> AppResult<Value> {
    let pf = panel_repo::faculty_row(pool, id).await?.ok_or_else(|| not_found("Faculty panel"))?;
    if !(pf.dean_status == "Forwarded" && pf.eco_status == "Pending") {
        return bad("This faculty panel is not waiting for the ECO");
    }
    panel_repo::set_eco_status(pool, id, "Approved").await?;
    Ok(ok_msg("Faculty panel approved"))
}

// ------------------------------------------------------------------ committees

pub async fn committees(pool: &PgPool) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let list: Vec<ExamSummary> = all_summaries(pool, &refs)
        .await?
        .into_iter()
        .filter(|e| matches!(e.committee_status.as_str(), "AC_Approved" | "Approved"))
        .collect();
    Ok(json!(list))
}

pub async fn approve_committee(pool: &PgPool, user: &CurrentUser, id: i64) -> AppResult<Value> {
    let e = ex_repo::exam(pool, id).await?.ok_or_else(|| not_found("Exam"))?;
    if e.committee_status != "AC_Approved" {
        return bad("This committee is not waiting for the ECO");
    }
    ex_repo::set_committee_status(pool, id, "Approved").await?;
    log_action(pool, id, user, "Committee approved by ECO").await?;
    Ok(ok_msg("Committee approved"))
}

// ------------------------------------------------------------------ routines

pub async fn routines(pool: &PgPool) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let list: Vec<ExamSummary> = all_summaries(pool, &refs)
        .await?
        .into_iter()
        .filter(|e| matches!(e.routine_status.as_str(), "Approval_Pending" | "Approved"))
        .collect();
    Ok(json!(list))
}

pub async fn decide_routine(pool: &PgPool, user: &CurrentUser, id: i64, r: &EcoRoutineReq) -> AppResult<Value> {
    let ctx = ex_repo::load_ctx(pool, id).await?;
    if ctx.exam.routine_status != "Approval_Pending" {
        return bad("This routine is not waiting for approval");
    }
    if r.decision == "return" {
        ex_repo::set_routine_status(pool, id, "Draft").await?;
        log_action(pool, id, user, "Routine returned by ECO for revision").await?;
        return Ok(ok_msg("Routine returned"));
    }
    let venue = required(&r.venue, "Venue")?;
    let mut parsed = vec![];
    for row in &r.rows {
        if !ctx.routines.iter().any(|x| x.course_id == row.course_id) {
            return bad("Unknown course in routine");
        }
        if !(1..=6).contains(&row.duration) {
            return bad("Duration must be 1–6 hours");
        }
        parsed.push((row.course_id, parse_date(&row.date, "Date")?, required(&row.time, "Start time")?, row.duration));
    }
    let mut tx = pool.begin().await?;
    for (course, date, time, hours) in &parsed {
        ex_repo::update_routine(&mut *tx, id, *course, *date, time, *hours).await?;
    }
    ex_repo::approve_routine(&mut *tx, id, &venue).await?;
    tx.commit().await?;
    log_action(pool, id, user, "Routine approved by ECO").await?;
    Ok(ok_msg("Routine approved"))
}

// ------------------------------------------------------------------ form fill-up

pub async fn form_fillups(pool: &PgPool) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let list: Vec<ExamSummary> = all_summaries(pool, &refs)
        .await?
        .into_iter()
        .filter(|e| matches!(e.ff_status.as_str(), "Initiated" | "Approved"))
        .collect();
    Ok(json!(list))
}

pub async fn set_ff_window(pool: &PgPool, user: &CurrentUser, id: i64, r: &FfWindowReq) -> AppResult<Value> {
    let e = ex_repo::exam(pool, id).await?.ok_or_else(|| not_found("Exam"))?;
    let start = parse_date(&r.ff_start, "Opens on")?;
    let close = parse_date(&r.ff_close, "Closes on")?;
    if close < start {
        return bad("Closing date must be after the opening date");
    }
    let first = match e.ff_status.as_str() {
        "Initiated" if e.routine_status == "Approved" => true,
        "Initiated" => return bad("Approve the routine first"),
        "Approved" => false,
        _ => return bad("Form fill-up has not been initiated by the committee chairman"),
    };
    ex_repo::set_ff_window(pool, id, start, close).await?;
    let msg = if first {
        format!("Form fill-up approved ({} – {})", fmt_date(Some(start)), fmt_date(Some(close)))
    } else {
        "Form fill-up dates changed".to_string()
    };
    log_action(pool, id, user, &msg).await?;
    Ok(ok_msg("Form fill-up window saved"))
}

// ------------------------------------------------------------------ students & fees

pub async fn students(pool: &PgPool) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ids = ex_repo::ids_with_applications(pool).await?;
    let mut out = vec![];
    for ctx in ex_repo::load_ctxs(pool, &ids).await? {
        let apps: Vec<ApplicationView> = ctx.apps.iter().filter_map(|a| ctx.app_view(&refs, a)).collect();
        out.push(json!({ "exam": ctx.summary(&refs, today()), "applications": apps, "eligible": ctx.eligible_apps().len() }));
    }
    Ok(json!(out))
}

pub async fn record_fee(pool: &PgPool, app_id: i64, r: &FeeReq) -> AppResult<Value> {
    let a = repository::applications::by_id(pool, app_id).await?.ok_or_else(|| not_found("Application"))?;
    if a.fee_status != "Due" {
        return bad("No fine is due for this application");
    }
    let date = parse_date(&r.date, "Payment date")?;
    let receipt = required(&r.receipt, "Receipt / transaction no.")?;
    repository::applications::set_fee_paid(pool, app_id, date, &receipt).await?;
    Ok(ok_msg("Payment recorded"))
}

// ------------------------------------------------------------------ sheets

pub async fn sheets(pool: &PgPool) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let list: Vec<ExamSummary> = all_summaries(pool, &refs)
        .await?
        .into_iter()
        .filter(|e| e.routine_status == "Approved" && e.applied_count > 0)
        .collect();
    Ok(json!(list))
}

pub async fn sheet(pool: &PgPool, id: i64, kind: &str) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = ex_repo::load_ctx(pool, id).await?;
    let rows: Vec<Value> = ctx
        .eligible_apps()
        .into_iter()
        .filter_map(|a| {
            ctx.student(a.student_id).map(|s| json!({ "roll": a.roll, "registration_no": s.registration_no, "name": s.name, "hall": refs.hall_name(s.hall_id) }))
        })
        .collect();
    Ok(json!({ "kind": if kind == "roll" { "roll" } else { "attendance" }, "exam": ctx.summary(&refs, today()), "rows": rows }))
}

// ------------------------------------------------------------------ results

pub async fn results(pool: &PgPool) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let list: Vec<ExamSummary> = all_summaries(pool, &refs)
        .await?
        .into_iter()
        .filter(|e| matches!(e.result_status.as_str(), "Tabulated" | "Published"))
        .collect();
    Ok(json!(list))
}

pub async fn publish(pool: &PgPool, user: &CurrentUser, id: i64) -> AppResult<Value> {
    let e = ex_repo::exam(pool, id).await?.ok_or_else(|| not_found("Exam"))?;
    if e.result_status != "Tabulated" {
        return bad(format!("The result is {} – nothing to publish", label(&e.result_status)));
    }
    ex_repo::set_result_status(pool, id, "Published").await?;
    log_action(pool, id, user, "Result published").await?;
    Ok(ok_msg("Result published"))
}
