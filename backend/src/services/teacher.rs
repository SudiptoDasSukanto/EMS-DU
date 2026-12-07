//! Teachers: course teacher (in-course marks), exam committee chairman (all
//! committee tasks), script examiner, tabulator and invigilator.

use std::collections::HashSet;

use serde_json::{json, Value};
use sqlx::PgPool;

use super::{auth, common, log_action, num_str, ok_msg, refs::Refs, rules};
use crate::{
    models::*,
    repository::{exams as ex_repo, operations as op_repo, panel as panel_repo},
    utils::{bad, fmt_date, forbidden, not_found, parse_date, required, today, AppResult},
};

// ================================================================== dashboard

pub async fn dashboard(pool: &PgPool, teacher: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let t = refs.teacher(teacher).ok_or_else(|| not_found("Teacher"))?;
    let d = auth::duties(pool, teacher).await?;
    let mut open_courses = 0;
    for c in &d.courses {
        if let Some(eid) = ex_repo::id_of_operation(pool, c.operation_id).await? {
            let ctx = ex_repo::load_ctx(pool, eid).await?;
            if ctx.exam.ie_status == "Open" && !ctx.submitted("Teacher", c.id) {
                open_courses += 1;
            }
        }
    }
    Ok(json!({
        "teacher": t,
        "organisation": t.department_id.map(|d| refs.dept_name(d)).unwrap_or_else(|| t.organization.clone()),
        "chair": d.chair.len(),
        "courses": d.courses.len(),
        "courses_to_submit": open_courses,
        "scripts": d.scripts.len(),
        "scripts_to_do": d.scripts.iter().filter(|s| matches!(s.status.as_str(), "HandedOver" | "Drafted")).count(),
        "tab": d.tab.len(),
        "invig": d.invig.len(),
    }))
}

// ================================================================== course teacher

pub async fn courses(pool: &PgPool, teacher: i64) -> AppResult<Value> {
    let t = today();
    let mut out = vec![];
    for c in op_repo::courses_of_teacher_with_exam(pool, teacher).await? {
        let Some(eid) = ex_repo::id_of_operation(pool, c.operation_id).await? else { continue };
        let ctx = ex_repo::load_ctx(pool, eid).await?;
        let has_head = ctx.template_of(c.id).map_or(false, |tpl| tpl.heads.iter().any(|h| h.provider == "Teacher"));
        out.push(json!({
            "course": c, "exam_id": eid, "exam_title": ctx.title(),
            "ie_status": ctx.exam.ie_status, "ie_end": ctx.exam.ie_end,
            "submitted": ctx.submitted("Teacher", c.id),
            "has_teacher_head": has_head,
            "can_enter": has_head && ctx.ie_window_open(t),
        }));
    }
    Ok(json!(out))
}

/// Shared by the course-teacher page (provider Teacher) and the tabulator page (provider Tabulator).
async fn marks_ctx(pool: &PgPool, teacher: i64, exam: i64, course: i64, provider: &str) -> AppResult<(ExamCtx, Course)> {
    let ctx = ex_repo::load_ctx(pool, exam).await?;
    let c = ctx.course(course).cloned().ok_or_else(|| not_found("Course"))?;
    let allowed = match provider {
        "Teacher" => c.teacher_id == Some(teacher),
        "Tabulator" => ctx.is_tabulator(teacher),
        _ => return bad("provider must be Teacher or Tabulator"),
    };
    if !allowed {
        return Err(forbidden());
    }
    Ok((ctx, c))
}

fn mark_students<'a>(ctx: &'a ExamCtx, provider: &str) -> Vec<&'a Student> {
    if provider == "Teacher" {
        ctx.students.iter().collect()
    } else {
        ctx.eligible_apps().into_iter().filter_map(|a| ctx.student(a.student_id)).collect()
    }
}

fn provider_heads(ctx: &ExamCtx, course: i64, provider: &str) -> Vec<(usize, Head)> {
    ctx.template_of(course)
        .map(|t| t.heads.iter().cloned().enumerate().filter(|(_, h)| h.provider == provider).collect())
        .unwrap_or_default()
}

fn marks_open(ctx: &ExamCtx, provider: &str) -> bool {
    provider == "Tabulator" || ctx.ie_window_open(today())
}

pub async fn marks_page(pool: &PgPool, teacher: i64, exam: i64, course: i64, provider: &str) -> AppResult<Value> {
    let (ctx, c) = marks_ctx(pool, teacher, exam, course, provider).await?;
    let heads = provider_heads(&ctx, course, provider);
    let submitted = ctx.submitted(provider, course);
    let open = marks_open(&ctx, provider);
    let att = if provider == "Teacher" {
        ctx.template_of(course).and_then(|t| t.heads.iter().find(|h| h.provider == "Attendance").cloned())
    } else {
        None
    };
    let students: Vec<Value> = mark_students(&ctx, provider)
        .into_iter()
        .map(|s| {
            let values: serde_json::Map<String, Value> =
                heads.iter().map(|(i, _)| (i.to_string(), json!(ctx.marks.get(&(course, s.id, *i as i32))))).collect();
            json!({
                "id": s.id, "registration_no": s.registration_no, "name": s.name, "attendance": s.attendance,
                "attendance_mark": att.as_ref().map(|h| rules::attendance_mark(s.attendance, h.marks)),
                "values": values,
            })
        })
        .collect();
    Ok(json!({
        "exam_title": ctx.title(), "course": c, "provider": provider,
        "heads": heads.iter().map(|(i, h)| json!({ "index": i, "name": h.name, "marks": h.marks })).collect::<Vec<_>>(),
        "attendance_head": att,
        "students": students,
        "submitted": submitted, "open": open, "locked": submitted || !open,
    }))
}

pub async fn save_marks(pool: &PgPool, teacher: i64, exam: i64, course: i64, r: &SaveMarksReq) -> AppResult<Value> {
    let provider = r.provider.as_str();
    let (ctx, _) = marks_ctx(pool, teacher, exam, course, provider).await?;
    if ctx.submitted(provider, course) {
        return bad("Final submission done – marks are locked");
    }
    if !marks_open(&ctx, provider) {
        return bad("The internal evaluation window is closed");
    }
    let heads = provider_heads(&ctx, course, provider);
    let students: Vec<i64> = mark_students(&ctx, provider).iter().map(|s| s.id).collect();
    for e in &r.entries {
        let head = heads.iter().find(|(i, _)| *i as i32 == e.head_index).ok_or_else(|| crate::utils::AppError::BadRequest("Unknown mark head".into()))?;
        if !students.contains(&e.student_id) {
            return bad("Unknown student");
        }
        if let Some(v) = e.value {
            if v < 0.0 || v > head.1.marks {
                return bad(format!("{}: marks must be between 0 and {}", head.1.name, num_str(head.1.marks)));
            }
        }
    }
    let mut tx = pool.begin().await?;
    for e in &r.entries {
        match e.value {
            Some(v) => ex_repo::upsert_mark(&mut *tx, exam, course, e.student_id, e.head_index, v).await?,
            None => ex_repo::delete_mark(&mut *tx, exam, course, e.student_id, e.head_index).await?,
        }
    }
    tx.commit().await?;
    if r.r#final {
        let fresh = ex_repo::load_ctx(pool, exam).await?;
        let missing = students.iter().any(|s| heads.iter().any(|(i, _)| !fresh.marks.contains_key(&(course, *s, *i as i32))));
        if missing {
            return bad("Fill every mark before final submission (draft saved)");
        }
        ex_repo::insert_submission(pool, exam, course, provider).await?;
        return Ok(ok_msg("Marks submitted"));
    }
    Ok(ok_msg("Draft saved"))
}

// ================================================================== committee chairman

async fn chair_exam(pool: &PgPool, teacher: i64, id: i64) -> AppResult<ExamCtx> {
    let ctx = ex_repo::load_ctx(pool, id).await?;
    if !(ctx.committee_approved() && ctx.chair() == Some(teacher)) {
        return Err(forbidden());
    }
    Ok(ctx)
}

pub async fn chair_list(pool: &PgPool, teacher: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ids = ex_repo::chair_ids(pool, teacher).await?;
    Ok(json!(common::summaries(pool, &refs, &ids).await?))
}

pub async fn chair_overview(pool: &PgPool, teacher: i64, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = chair_exam(pool, teacher, id).await?;
    Ok(json!({
        "exam": ctx.summary(&refs, today()),
        "invigilators": ctx.invigilators.len(),
        "tabulators": ctx.committee.iter().filter(|m| m.member_type == 4).count(),
        "examiners_ok": ctx.examiners_ok(),
        "topsheets_total": ctx.topsheets.len(),
        "topsheets_finalized": ctx.topsheets.iter().filter(|t| t.status == "Finalized").count(),
    }))
}

// ---- routine

pub async fn routine(pool: &PgPool, teacher: i64, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = chair_exam(pool, teacher, id).await?;
    let editable = matches!(ctx.exam.routine_status.as_str(), "Not_Created" | "Draft");
    let draft: Vec<Value> = ctx
        .written_courses()
        .into_iter()
        .map(|c| {
            let r = ctx.routines.iter().find(|r| r.course_id == c.id);
            json!({
                "course_id": c.id, "course_code": c.code, "course_title": c.title,
                "date": r.map(|r| r.exam_date), "time": r.map(|r| r.start_time.clone()).unwrap_or_else(|| "10:00".into()),
                "duration": r.map(|r| r.duration_hours).unwrap_or(4),
            })
        })
        .collect();
    Ok(json!({
        "exam": ctx.summary(&refs, today()), "editable": editable,
        "rows": if editable { draft } else { common::routine_rows(&ctx) }, "venue": ctx.exam.venue,
    }))
}

pub async fn save_routine(pool: &PgPool, user: &CurrentUser, teacher: i64, id: i64, r: &ChairRoutineReq) -> AppResult<Value> {
    let ctx = chair_exam(pool, teacher, id).await?;
    if !matches!(ctx.exam.routine_status.as_str(), "Not_Created" | "Draft") {
        return bad("The routine can no longer be edited");
    }
    let written: Vec<i64> = ctx.written_courses().iter().map(|c| c.id).collect();
    let mut rows = vec![];
    for row in &r.rows {
        if !written.contains(&row.course_id) {
            return bad("Only written (theory) courses belong in the routine");
        }
        if !(1..=6).contains(&row.duration) {
            return bad("Duration must be 1–6 hours");
        }
        rows.push((row.course_id, parse_date(&row.date, "Date")?, required(&row.time, "Start time")?, row.duration));
    }
    let dates: HashSet<_> = rows.iter().map(|r| r.1).collect();
    if dates.len() != rows.len() {
        return bad("Two exams are on the same date");
    }
    let mut tx = pool.begin().await?;
    ex_repo::delete_routines(&mut *tx, id).await?;
    for (c, d, t, h) in &rows {
        ex_repo::insert_routine(&mut *tx, id, *c, *d, t, *h).await?;
    }
    let status = if r.forward { "Approval_Pending" } else { "Draft" };
    ex_repo::set_routine_status(&mut *tx, id, status).await?;
    tx.commit().await?;
    if r.forward {
        log_action(pool, id, user, "Routine forwarded to ECO").await?;
        return Ok(ok_msg("Routine forwarded to the ECO"));
    }
    if ctx.exam.routine_status == "Not_Created" {
        log_action(pool, id, user, "Routine drafted").await?;
    }
    Ok(ok_msg("Routine saved as draft"))
}

pub async fn routine_change_request(pool: &PgPool, user: &CurrentUser, teacher: i64, id: i64) -> AppResult<Value> {
    let ctx = chair_exam(pool, teacher, id).await?;
    if ctx.exam.routine_status != "Approved" {
        return bad("Only an approved routine can be re-opened");
    }
    ex_repo::set_routine_status(pool, id, "Draft").await?;
    log_action(pool, id, user, "Chairman re-opened the routine for a change request").await?;
    Ok(ok_msg("Routine re-opened – edit and forward again"))
}

// ---- form fill-up initiation

pub async fn initiate_ff(pool: &PgPool, user: &CurrentUser, teacher: i64, id: i64) -> AppResult<Value> {
    let ctx = chair_exam(pool, teacher, id).await?;
    if ctx.exam.routine_status == "Not_Created" {
        return bad("Prepare the routine first");
    }
    if ctx.exam.ff_status != "Pending" {
        return bad("Form fill-up has already been initiated");
    }
    ex_repo::set_ff_status(pool, id, "Initiated").await?;
    log_action(pool, id, user, "Form fill-up initiated").await?;
    Ok(ok_msg("Form fill-up initiated"))
}

// ---- invigilators

/// committee members + approved examiner panel of the department (deduplicated, in order)
async fn committee_and_panel(pool: &PgPool, ctx: &ExamCtx) -> AppResult<Vec<i64>> {
    let mut ids: Vec<i64> = ctx.committee.iter().map(|m| m.teacher_id).collect();
    for t in panel_repo::candidates(pool, ctx.dept.id).await? {
        if !ids.contains(&t) {
            ids.push(t);
        }
    }
    Ok(ids)
}

async fn invig_pool(pool: &PgPool, refs: &Refs, ctx: &ExamCtx) -> AppResult<Vec<i64>> {
    Ok(committee_and_panel(pool, ctx)
        .await?
        .into_iter()
        .filter(|t| refs.teacher(*t).map_or(false, |t| t.kind == "Internal"))
        .collect())
}

pub async fn invigilators(pool: &PgPool, teacher: i64, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = chair_exam(pool, teacher, id).await?;
    let pool_ids = invig_pool(pool, &refs, &ctx).await?;
    let courses: Vec<Value> = ctx
        .written_courses()
        .into_iter()
        .map(|c| {
            let list: Vec<&Invigilator> = ctx.invigilators.iter().filter(|i| i.course_id == c.id).collect();
            let available: Vec<i64> = pool_ids.iter().copied().filter(|t| !list.iter().any(|i| i.teacher_id == *t)).collect();
            json!({ "course": c, "routine": ctx.routines.iter().find(|r| r.course_id == c.id), "invigilators": list, "available": available })
        })
        .collect();
    Ok(json!({ "exam": ctx.summary(&refs, today()), "courses": courses }))
}

pub async fn add_invigilator(pool: &PgPool, teacher: i64, id: i64, r: &InvigilatorReq) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = chair_exam(pool, teacher, id).await?;
    if !ctx.written_courses().iter().any(|c| c.id == r.course_id) {
        return bad("Unknown course");
    }
    if !invig_pool(pool, &refs, &ctx).await?.contains(&r.teacher_id) {
        return bad("Select an internal teacher from the committee or examiner panel");
    }
    let chief = !ctx.invigilators.iter().any(|i| i.course_id == r.course_id);
    ex_repo::insert_invigilator(pool, id, r.course_id, r.teacher_id, chief).await?;
    Ok(ok_msg("Invigilator added"))
}

pub async fn make_chief(pool: &PgPool, teacher: i64, id: i64, inv: i64) -> AppResult<Value> {
    let ctx = chair_exam(pool, teacher, id).await?;
    let i = ctx.invigilators.iter().find(|i| i.id == inv).ok_or_else(|| not_found("Invigilator"))?;
    ex_repo::set_chief_only(pool, id, i.course_id, i.id).await?;
    Ok(ok_msg("Chief invigilator changed"))
}

pub async fn delete_invigilator(pool: &PgPool, teacher: i64, id: i64, inv: i64) -> AppResult<Value> {
    let ctx = chair_exam(pool, teacher, id).await?;
    let i = ctx.invigilators.iter().find(|i| i.id == inv).ok_or_else(|| not_found("Invigilator"))?;
    let mut tx = pool.begin().await?;
    ex_repo::delete_invigilator(&mut *tx, inv).await?;
    if i.is_chief {
        if let Some(next) = ctx.invigilators.iter().find(|x| x.course_id == i.course_id && x.id != i.id) {
            ex_repo::set_chief_only(&mut *tx, id, i.course_id, next.id).await?;
        }
    }
    tx.commit().await?;
    Ok(ok_msg("Invigilator removed"))
}

// ---- tabulators

pub async fn tabulators(pool: &PgPool, teacher: i64, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = chair_exam(pool, teacher, id).await?;
    let cands: Vec<i64> = panel_repo::candidates(pool, ctx.dept.id).await?.into_iter().filter(|t| !ctx.is_member(*t)).collect();
    let tabs: Vec<&CommitteeMember> = ctx.committee.iter().filter(|m| m.member_type == 4).collect();
    Ok(json!({ "exam": ctx.summary(&refs, today()), "tabulators": tabs, "candidates": cands }))
}

pub async fn add_tabulator(pool: &PgPool, user: &CurrentUser, teacher: i64, id: i64, t: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = chair_exam(pool, teacher, id).await?;
    if ctx.is_member(t) || !panel_repo::candidates(pool, ctx.dept.id).await?.contains(&t) {
        return bad("Select a teacher from the approved examiner panel");
    }
    ex_repo::insert_committee_member(pool, id, t, 4).await?;
    log_action(pool, id, user, &format!("Tabulator added: {}", refs.t_name(Some(t)))).await?;
    Ok(ok_msg("Tabulator added"))
}

pub async fn delete_tabulator(pool: &PgPool, teacher: i64, id: i64, member: i64) -> AppResult<Value> {
    let ctx = chair_exam(pool, teacher, id).await?;
    let m = ctx.committee.iter().find(|m| m.id == member && m.member_type == 4).ok_or_else(|| not_found("Tabulator"))?;
    if ctx.committee.iter().filter(|m| m.member_type == 4).count() <= 1 {
        return bad("At least one tabulator is required");
    }
    ex_repo::delete_committee_member(pool, m.id).await?;
    Ok(ok_msg("Tabulator removed"))
}

// ---- question setters & script examiners

const ROLES: [&str; 4] = ["QS", "First", "Second", "Third"];

pub async fn examiners(pool: &PgPool, teacher: i64, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = chair_exam(pool, teacher, id).await?;
    let courses: Vec<Value> = ctx
        .written_courses()
        .into_iter()
        .map(|c| {
            let cells: serde_json::Map<String, Value> = ROLES
                .iter()
                .map(|r| {
                    let cur = ctx.examiner(c.id, r);
                    let ts = ctx.topsheet(c.id, r);
                    (
                        r.to_string(),
                        json!({ "teacher_id": cur.map(|x| x.teacher_id), "topsheet_status": ts.map(|t| t.status.clone()), "locked": ts.map_or(false, |t| t.status != "New") }),
                    )
                })
                .collect();
            json!({ "course": c, "roles": cells })
        })
        .collect();
    Ok(json!({ "exam": ctx.summary(&refs, today()), "pool": committee_and_panel(pool, &ctx).await?, "courses": courses }))
}

pub async fn save_examiners(pool: &PgPool, teacher: i64, id: i64, r: &ExaminersReq) -> AppResult<Value> {
    let ctx = chair_exam(pool, teacher, id).await?;
    let pool_ids = committee_and_panel(pool, &ctx).await?;
    let written: Vec<i64> = ctx.written_courses().iter().map(|c| c.id).collect();
    for a in &r.assignments {
        if !ROLES.contains(&a.role.as_str()) || !written.contains(&a.course_id) {
            return bad("Invalid examiner assignment");
        }
        if let Some(t) = a.teacher_id {
            if !pool_ids.contains(&t) {
                return bad("Examiners must come from the committee or the approved examiner panel");
            }
        }
    }
    let mut tx = pool.begin().await?;
    for a in &r.assignments {
        if ctx.topsheet(a.course_id, &a.role).map_or(false, |t| t.status != "New") {
            continue; // scripts already handed over – assignment is locked
        }
        let unchanged = ctx.examiner(a.course_id, &a.role).map(|x| x.teacher_id) == a.teacher_id;
        if unchanged {
            continue;
        }
        ex_repo::delete_examiner_slot(&mut *tx, id, a.course_id, &a.role).await?;
        ex_repo::delete_topsheet_slot(&mut *tx, id, a.course_id, &a.role).await?;
        if let Some(t) = a.teacher_id {
            ex_repo::insert_examiner(&mut *tx, id, a.course_id, &a.role, t).await?;
            if a.role != "QS" {
                ex_repo::insert_topsheet(&mut *tx, id, a.course_id, &a.role, t).await?;
            }
        }
    }
    tx.commit().await?;
    Ok(ok_msg("Examiners saved"))
}

// ---- tabulation template

fn default_heads(course_type: &str) -> Vec<Head> {
    let h = |n: &str, m: f64, p: &str| Head { name: n.into(), marks: m, provider: p.into() };
    match course_type {
        "Theory" => vec![h("Class Attendance", 5.0, "Attendance"), h("In-course Assessment", 25.0, "Teacher"), h("Final Examination", 70.0, "Script")],
        "Lab" => vec![h("Lab Performance", 60.0, "Teacher"), h("Lab Final", 40.0, "Tabulator")],
        _ => vec![h("Viva Voce", 100.0, "Tabulator")],
    }
}

fn template_locked(ctx: &ExamCtx) -> bool {
    ctx.exam.ie_status == "Open" || ctx.exam.result_status != "Not_Ready"
}

pub async fn templates(pool: &PgPool, teacher: i64, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = chair_exam(pool, teacher, id).await?;
    let courses: Vec<Value> = ctx
        .courses
        .iter()
        .map(|c| {
            let t = ctx.template_of(c.id);
            json!({ "course": c, "saved": t.is_some(), "heads": t.map(|t| t.heads.clone()).unwrap_or_else(|| default_heads(&c.course_type)) })
        })
        .collect();
    Ok(json!({ "exam": ctx.summary(&refs, today()), "locked": template_locked(&ctx), "courses": courses }))
}

pub async fn save_template(pool: &PgPool, user: &CurrentUser, teacher: i64, id: i64, course: i64, r: &TemplateReq) -> AppResult<Value> {
    let ctx = chair_exam(pool, teacher, id).await?;
    if template_locked(&ctx) {
        return bad("Templates are locked while the internal evaluation window is open or after tabulation");
    }
    if ctx.course(course).is_none() {
        return Err(not_found("Course"));
    }
    let heads: Vec<Head> = r
        .heads
        .iter()
        .filter(|h| !h.name.trim().is_empty() && !h.provider.is_empty())
        .map(|h| Head { name: h.name.trim().into(), marks: h.marks, provider: h.provider.clone() })
        .collect();
    if heads.iter().any(|h| !matches!(h.provider.as_str(), "Script" | "Teacher" | "Tabulator" | "Attendance") || h.marks < 0.0) {
        return bad("Invalid mark head");
    }
    let total: f64 = heads.iter().map(|h| h.marks).sum();
    if (total - 100.0).abs() > 1e-9 {
        return bad(format!("Heads add up to {}, not 100", num_str(total)));
    }
    if heads.iter().filter(|h| h.provider == "Script").count() > 1 {
        return bad("Only one final-exam (script) head per course");
    }
    let mut tx = pool.begin().await?;
    let tid = ex_repo::upsert_template(&mut *tx, id, course).await?;
    ex_repo::delete_template_heads(&mut *tx, tid).await?;
    for (i, h) in heads.iter().enumerate() {
        ex_repo::insert_template_head(&mut *tx, tid, i as i32, h).await?;
    }
    tx.commit().await?;
    let all = ctx.courses.iter().all(|c| c.id == course || ctx.template_of(c.id).is_some());
    if all && ctx.exam.template_status != "Completed" {
        ex_repo::set_template_status(pool, id, "Completed").await?;
        log_action(pool, id, user, "Tabulation template completed").await?;
    }
    Ok(ok_msg("Template saved"))
}

// ---- internal evaluation window

pub async fn ie(pool: &PgPool, teacher: i64, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = chair_exam(pool, teacher, id).await?;
    let courses: Vec<Value> = ctx
        .courses
        .iter()
        .filter(|c| ctx.template_of(c.id).map_or(false, |t| t.heads.iter().any(|h| h.provider == "Teacher")))
        .map(|c| json!({ "course": c, "teacher_name": refs.t_name(c.teacher_id), "submitted": ctx.submitted("Teacher", c.id) }))
        .collect();
    Ok(json!({ "exam": ctx.summary(&refs, today()), "courses": courses }))
}

pub async fn set_ie(pool: &PgPool, user: &CurrentUser, teacher: i64, id: i64, r: &IeWindowReq) -> AppResult<Value> {
    let ctx = chair_exam(pool, teacher, id).await?;
    if r.action == "close" {
        if ctx.exam.ie_status != "Open" {
            return bad("The window is not open");
        }
        ex_repo::close_ie(pool, id).await?;
        log_action(pool, id, user, "Internal evaluation window closed").await?;
        return Ok(ok_msg("Window closed"));
    }
    if ctx.exam.template_status != "Completed" {
        return bad("Complete the tabulation template first");
    }
    let start = parse_date(&r.ie_start, "Start date")?;
    let end = parse_date(&r.ie_end, "End date")?;
    if end < start {
        return bad("End date must be after the start date");
    }
    ex_repo::open_ie(pool, id, start, end).await?;
    if ctx.exam.ie_status != "Open" {
        log_action(pool, id, user, &format!("Internal evaluation opened until {}", fmt_date(Some(end)))).await?;
    }
    Ok(ok_msg("Window open"))
}

// ---- script evaluation status

pub async fn scripts_status(pool: &PgPool, teacher: i64, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = chair_exam(pool, teacher, id).await?;
    let topsheets: Vec<Value> = ctx
        .topsheets
        .iter()
        .map(|t| json!({ "topsheet": t, "course_code": ctx.course(t.course_id).map(|c| c.code.clone()) }))
        .collect();
    let third: Vec<Value> = ctx
        .written_courses()
        .into_iter()
        .filter_map(|c| {
            let n = ctx.needs_third(c.id).len();
            (n > 0).then(|| json!({ "course_code": c.code, "count": n, "third_assigned": ctx.examiner(c.id, "Third").is_some() }))
        })
        .collect();
    Ok(json!({ "exam": ctx.summary(&refs, today()), "topsheets": topsheets, "eligible": ctx.eligible_apps().len(), "third_needed": third }))
}

pub async fn hand_over(pool: &PgPool, teacher: i64, id: i64, ts: i64) -> AppResult<Value> {
    let ctx = chair_exam(pool, teacher, id).await?;
    let t = ctx.topsheets.iter().find(|t| t.id == ts).ok_or_else(|| not_found("Top sheet"))?;
    if t.status != "New" {
        return bad("Scripts were already handed over");
    }
    if ctx.eligible_apps().is_empty() {
        return bad("No eligible students yet");
    }
    ex_repo::hand_over_topsheet(pool, ts, today()).await?;
    Ok(ok_msg("Scripts handed over"))
}

// ---- tabulation sheet & result submission

pub async fn chair_tabsheet(pool: &PgPool, teacher: i64, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = chair_exam(pool, teacher, id).await?;
    let missing = ctx.tabsheet_missing();
    let (_, complete) = ctx.tabulate();
    Ok(json!({
        "exam": ctx.summary(&refs, today()), "missing": missing, "ready": complete && missing.is_empty(),
        "sheet": ctx.tab_sheet(&refs),
    }))
}

pub async fn submit_result(pool: &PgPool, user: &CurrentUser, teacher: i64, id: i64) -> AppResult<Value> {
    let ctx = chair_exam(pool, teacher, id).await?;
    if ctx.exam.result_status != "Not_Ready" {
        return bad("The tabulation was already submitted");
    }
    let (_, complete) = ctx.tabulate();
    if !(complete && ctx.tabsheet_missing().is_empty()) {
        return bad("The tabulation sheet is not complete yet");
    }
    ex_repo::set_result_status(pool, id, "Tabulated").await?;
    log_action(pool, id, user, "Tabulation submitted to ECO").await?;
    Ok(ok_msg("Submitted to the ECO"))
}

// ================================================================== script examiner

pub async fn my_scripts(pool: &PgPool, teacher: i64) -> AppResult<Value> {
    let mut out = vec![];
    for t in ex_repo::topsheets_of_teacher(pool, teacher).await? {
        let ctx = ex_repo::load_ctx(pool, t.exam_id).await?;
        out.push(json!({ "topsheet": t, "course": ctx.course(t.course_id), "exam_title": ctx.title() }));
    }
    Ok(json!(out))
}

async fn my_topsheet(pool: &PgPool, teacher: i64, id: i64) -> AppResult<(Topsheet, ExamCtx)> {
    let t = ex_repo::topsheet(pool, id).await?.ok_or_else(|| not_found("Top sheet"))?;
    if t.teacher_id != teacher || t.status == "New" {
        return Err(forbidden());
    }
    let ctx = ex_repo::load_ctx(pool, t.exam_id).await?;
    Ok((t, ctx))
}

fn script_max(ctx: &ExamCtx, course: i64) -> f64 {
    ctx.template_of(course).and_then(|t| t.heads.iter().find(|h| h.provider == "Script")).map(|h| h.marks).unwrap_or(70.0)
}

/// rolls in this bundle (third examiner: only scripts that need a third mark)
fn bundle(ctx: &ExamCtx, t: &Topsheet) -> Vec<(i32, i64)> {
    let third = if t.role == "Third" { Some(ctx.needs_third(t.course_id)) } else { None };
    ctx.eligible_apps()
        .into_iter()
        .filter(|a| match &third {
            Some(list) => list.contains(&a.student_id) || ctx.script_marks.contains_key(&(t.id, a.student_id)),
            None => true,
        })
        .map(|a| (a.roll, a.student_id))
        .collect()
}

pub async fn script_page(pool: &PgPool, teacher: i64, id: i64) -> AppResult<Value> {
    let (t, ctx) = my_topsheet(pool, teacher, id).await?;
    let rows: Vec<Value> = bundle(&ctx, &t)
        .into_iter()
        .map(|(roll, s)| json!({ "roll": roll, "student_id": s, "value": ctx.script_marks.get(&(t.id, s)) }))
        .collect();
    Ok(json!({
        "topsheet": t, "course": ctx.course(t.course_id), "exam_title": ctx.title(),
        "max": script_max(&ctx, t.course_id), "locked": t.status == "Finalized", "rows": rows,
    }))
}

pub async fn save_scripts(pool: &PgPool, teacher: i64, id: i64, r: &SaveScriptsReq) -> AppResult<Value> {
    let (t, ctx) = my_topsheet(pool, teacher, id).await?;
    if t.status == "Finalized" {
        return bad("Finalized – marks are locked");
    }
    let max = script_max(&ctx, t.course_id);
    let allowed: Vec<i64> = bundle(&ctx, &t).into_iter().map(|(_, s)| s).collect();
    for e in &r.entries {
        if !allowed.contains(&e.student_id) {
            return bad("Script is not in this bundle");
        }
        if e.value.map_or(false, |v| v < 0.0) {
            return bad("Marks cannot be negative");
        }
    }
    let mut tx = pool.begin().await?;
    for e in &r.entries {
        match e.value {
            Some(v) => ex_repo::upsert_script_mark(&mut *tx, t.id, e.student_id, v.min(max)).await?,
            None => ex_repo::delete_script_mark(&mut *tx, t.id, e.student_id).await?,
        }
    }
    let missing = allowed.iter().any(|s| {
        let entry = r.entries.iter().find(|e| e.student_id == *s);
        match entry {
            Some(e) => e.value.is_none(),
            None => !ctx.script_marks.contains_key(&(t.id, *s)),
        }
    });
    if r.r#final && !missing {
        ex_repo::set_topsheet_status(&mut *tx, t.id, "Finalized", Some(today())).await?;
        tx.commit().await?;
        return Ok(ok_msg("Marks finalized"));
    }
    ex_repo::set_topsheet_status(&mut *tx, t.id, "Drafted", None).await?;
    tx.commit().await?;
    if r.r#final {
        return bad("Every script needs a mark before finalizing (draft saved)");
    }
    Ok(ok_msg("Draft saved"))
}

// ================================================================== tabulator & invigilator

pub async fn tabulator_duties(pool: &PgPool, teacher: i64) -> AppResult<Value> {
    let mut rows = vec![];
    for eid in ex_repo::tabulator_ids(pool, teacher).await? {
        let ctx = ex_repo::load_ctx(pool, eid).await?;
        for c in &ctx.courses {
            if ctx.template_of(c.id).map_or(false, |t| t.heads.iter().any(|h| h.provider == "Tabulator")) {
                rows.push(json!({ "exam_id": eid, "exam_title": ctx.title(), "course": c, "submitted": ctx.submitted("Tabulator", c.id) }));
            }
        }
    }
    Ok(json!(rows))
}

pub async fn invigilation(pool: &PgPool, teacher: i64) -> AppResult<Value> {
    let mut rows = vec![];
    for i in ex_repo::invigilators_of_teacher(pool, teacher).await? {
        let ctx = ex_repo::load_ctx(pool, i.exam_id).await?;
        let r = ctx.routines.iter().find(|r| r.course_id == i.course_id);
        rows.push(json!({
            "date": r.map(|r| r.exam_date), "time": r.map(|r| r.start_time.clone()),
            "course": ctx.course(i.course_id), "exam_title": ctx.title(), "venue": ctx.exam.venue, "chief": i.is_chief,
        }));
    }
    Ok(json!(rows))
}
