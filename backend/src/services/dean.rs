//! Dean: approves department examiner panels, forwards the faculty panel to the
//! ECO, recommends exam committees and records the Academic Committee decision.

use serde_json::{json, Value};
use sqlx::PgPool;

use super::{common, log_action, ok_msg, refs::Refs};
use crate::{
    models::*,
    repository::{exams as ex_repo, panel as panel_repo},
    utils::{bad, fmt_date, forbidden, not_found, parse_date, required, AppResult},
};

async fn faculty_exam(pool: &PgPool, fac: i64, id: i64) -> AppResult<ExamCtx> {
    let ctx = ex_repo::load_ctx(pool, id).await?;
    if ctx.dept.faculty_id != fac {
        return Err(forbidden());
    }
    Ok(ctx)
}

pub async fn dashboard(pool: &PgPool, fac: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let depts = refs.dept_ids_of_faculty(fac);
    let waiting = panel_repo::department_rows(pool).await?.iter().filter(|p| depts.contains(&p.department_id) && p.status == "Submitted").count();
    let ids = ex_repo::ids_of_faculty(pool, fac).await?;
    let exams = common::summaries(pool, &refs, &ids).await?;
    Ok(json!({
        "faculty": refs.faculty(fac),
        "panels_waiting": waiting,
        "committees_to_recommend": exams.iter().filter(|e| e.committee_status == "Forwarded_to_Dean").count(),
        "awaiting_ac": exams.iter().filter(|e| e.committee_status == "Dean_Approved").count(),
        "exams": exams,
    }))
}

pub async fn panel(pool: &PgPool, fac: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let depts = refs.dept_ids_of_faculty(fac);
    let counts = panel_repo::member_counts(pool).await?;
    let frows = panel_repo::faculty_rows(pool).await?;
    let drows = panel_repo::department_rows(pool).await?;
    let mut out = vec![];
    for s in panel_repo::sessions(pool).await? {
        let pf = frows.iter().find(|p| p.session_id == s.id && p.faculty_id == fac);
        let rows: Vec<Value> = drows
            .iter()
            .filter(|p| p.session_id == s.id && depts.contains(&p.department_id))
            .map(|p| json!({ "row": p, "department": refs.dept(p.department_id), "members": counts.get(&(s.id, p.department_id)).copied().unwrap_or(0) }))
            .collect();
        let all_approved = drows.iter().filter(|p| p.session_id == s.id && depts.contains(&p.department_id)).all(|p| p.status == "Approved")
            && !rows.is_empty();
        out.push(json!({ "session": s, "faculty_row": pf, "departments": rows, "all_approved": all_approved }));
    }
    Ok(json!({ "faculty": refs.faculty(fac), "sessions": out }))
}

async fn own_dept_row(pool: &PgPool, fac: i64, id: i64) -> AppResult<PanelDepartment> {
    let refs = Refs::load(pool).await?;
    let p = panel_repo::department_row(pool, id).await?.ok_or_else(|| not_found("Department panel"))?;
    if !refs.dept_ids_of_faculty(fac).contains(&p.department_id) {
        return Err(forbidden());
    }
    Ok(p)
}

pub async fn approve_department_panel(pool: &PgPool, fac: i64, id: i64) -> AppResult<Value> {
    let p = own_dept_row(pool, fac, id).await?;
    if p.status != "Submitted" {
        return bad("Only a submitted panel can be approved");
    }
    panel_repo::set_department_status(pool, id, "Approved", &p.note).await?;
    Ok(ok_msg("Department panel approved"))
}

pub async fn reopen_department_panel(pool: &PgPool, fac: i64, id: i64) -> AppResult<Value> {
    let p = own_dept_row(pool, fac, id).await?;
    let pf = panel_repo::faculty_rows(pool).await?.into_iter().find(|f| f.session_id == p.session_id && f.faculty_id == fac);
    if p.status != "Approved" || pf.map_or(true, |f| f.dean_status != "Pending") {
        return bad("This panel can no longer be re-opened");
    }
    panel_repo::set_department_status(pool, id, "Pending", &p.note).await?;
    Ok(ok_msg("Re-opened for the department"))
}

pub async fn return_department_panel(pool: &PgPool, fac: i64, id: i64, note: &str) -> AppResult<Value> {
    let p = own_dept_row(pool, fac, id).await?;
    let note = required(note, "Reason")?;
    if p.status != "Submitted" {
        return bad("Only a submitted panel can be returned");
    }
    panel_repo::set_department_status(pool, id, "Returned", &note).await?;
    Ok(ok_msg("Returned to the department"))
}

pub async fn forward_faculty_panel(pool: &PgPool, fac: i64, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let pf = panel_repo::faculty_row(pool, id).await?.ok_or_else(|| not_found("Faculty panel"))?;
    if pf.faculty_id != fac {
        return Err(forbidden());
    }
    if pf.dean_status != "Pending" {
        return bad("Already forwarded");
    }
    let depts = refs.dept_ids_of_faculty(fac);
    let rows: Vec<PanelDepartment> = panel_repo::department_rows(pool)
        .await?
        .into_iter()
        .filter(|p| p.session_id == pf.session_id && depts.contains(&p.department_id))
        .collect();
    if rows.is_empty() || rows.iter().any(|p| p.status != "Approved") {
        return bad("Approve every department first");
    }
    panel_repo::set_dean_status(pool, id, "Forwarded").await?;
    Ok(ok_msg("Faculty panel forwarded to ECO"))
}

pub async fn committees(pool: &PgPool, fac: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ids = ex_repo::ids_of_faculty(pool, fac).await?;
    let list: Vec<ExamSummary> =
        common::summaries(pool, &refs, &ids).await?.into_iter().filter(|e| e.committee_status != "Pending").collect();
    Ok(json!(list))
}

pub async fn recommend(pool: &PgPool, user: &CurrentUser, fac: i64, id: i64) -> AppResult<Value> {
    let ctx = faculty_exam(pool, fac, id).await?;
    if ctx.exam.committee_status != "Forwarded_to_Dean" {
        return bad("This committee is not waiting for the Dean");
    }
    ex_repo::set_committee_status(pool, id, "Dean_Approved").await?;
    log_action(pool, id, user, "Recommended by Dean, sent to Academic Committee").await?;
    Ok(ok_msg("Sent to the Academic Committee"))
}

pub async fn ac_decision(pool: &PgPool, user: &CurrentUser, fac: i64, id: i64, r: &AcDecisionReq) -> AppResult<Value> {
    let ctx = faculty_exam(pool, fac, id).await?;
    if ctx.exam.committee_status != "Dean_Approved" {
        return bad("This committee is not waiting for the Academic Committee");
    }
    let meeting = required(&r.meeting, "Meeting no.")?;
    if r.decision == "return" {
        ex_repo::set_committee_status(pool, id, "Returned").await?;
        log_action(pool, id, user, &format!("Returned: not approved by Academic Committee (Meeting {meeting})")).await?;
        return Ok(ok_msg("Returned to the department"));
    }
    let date = parse_date(&r.date, "Meeting date")?;
    let resolution = required(&r.resolution, "Resolution no.")?;
    ex_repo::set_committee_status(pool, id, "AC_Approved").await?;
    log_action(
        pool,
        id,
        user,
        &format!("Academic Committee approved (Meeting {meeting}, {}, Resolution {resolution})", fmt_date(Some(date))),
    )
    .await?;
    Ok(ok_msg("Recorded – sent to ECO"))
}

/// Return a committee to the department (Dean while it is with the Dean, ECO while it is with the ECO).
pub async fn return_committee(pool: &PgPool, user: &CurrentUser, id: i64, note: &str) -> AppResult<Value> {
    let ctx = ex_repo::load_ctx(pool, id).await?;
    let note = required(note, "Reason")?;
    let who = match user.role.as_str() {
        "dean" if user.faculty_id == Some(ctx.dept.faculty_id) && ctx.exam.committee_status == "Forwarded_to_Dean" => "Dean",
        "eco" if ctx.exam.committee_status == "AC_Approved" => "ECO",
        "dean" | "eco" => return bad("The committee cannot be returned at this stage"),
        _ => return Err(forbidden()),
    };
    ex_repo::set_committee_status(pool, id, "Returned").await?;
    log_action(pool, id, user, &format!("Returned by {who}: {note}")).await?;
    Ok(ok_msg("Returned to the department"))
}
