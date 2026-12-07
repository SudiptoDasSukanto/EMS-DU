//! Department Chairman office: academic operations, examiner panel, exams &
//! committee, collegiate decision on form fill-up.

use serde_json::{json, Value};
use sqlx::PgPool;

use super::{common, log_action, ok_msg, refs::Refs, rules};
use crate::{
    models::*,
    repository::{self, exams as ex_repo, operations as op_repo, panel as panel_repo},
    utils::{bad, forbidden, not_found, parse_date, required, today, AppError, AppResult},
};

async fn own_op(pool: &PgPool, dept: i64, id: i64) -> AppResult<Operation> {
    let op = op_repo::by_id(pool, id).await?.ok_or_else(|| not_found("Academic operation"))?;
    if op.department_id != dept {
        return Err(forbidden());
    }
    Ok(op)
}

async fn own_exam(pool: &PgPool, dept: i64, id: i64) -> AppResult<ExamCtx> {
    let ctx = ex_repo::load_ctx(pool, id).await?;
    if ctx.dept.id != dept {
        return Err(forbidden());
    }
    Ok(ctx)
}

// ------------------------------------------------------------------ dashboard

pub async fn dashboard(pool: &PgPool, dept: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ids = ex_repo::ids_of_department(pool, dept).await?;
    let ctxs = ex_repo::load_ctxs(pool, &ids).await?;
    let sessions = panel_repo::sessions(pool).await?;
    let active = sessions.iter().find(|s| s.active);
    let panel_status = match active {
        Some(s) => panel_repo::department_row_for(pool, s.id, dept).await?.map(|p| p.status),
        None => None,
    };
    let ff_pending: usize = ctxs.iter().map(|c| c.apps.iter().filter(|a| a.dept_status == "Pending").count()).sum();
    let comm_todo = ctxs.iter().filter(|c| matches!(c.exam.committee_status.as_str(), "Pending" | "Returned")).count();
    let d = refs.dept(dept).ok_or_else(|| not_found("Department"))?;
    Ok(json!({
        "department": d,
        "chairman_name": refs.t_name(d.chairman_teacher_id),
        "operations": op_repo::of_department(pool, dept).await?.len(),
        "panel_status": panel_status,
        "committees_to_fix": comm_todo,
        "ff_pending": ff_pending,
        "exams": ctxs.iter().map(|c| c.summary(&refs, today())).collect::<Vec<_>>(),
    }))
}

// ------------------------------------------------------------------ academic operations

pub async fn operations(pool: &PgPool, dept: i64) -> AppResult<Value> {
    let counts = op_repo::counts(pool, dept).await?;
    let mut out = vec![];
    for o in op_repo::of_department(pool, dept).await? {
        let (courses, students) = counts.get(&o.id).copied().unwrap_or((0, 0));
        let has_exam = ex_repo::id_of_operation(pool, o.id).await?.is_some();
        out.push(json!({ "operation": o, "courses": courses, "students": students, "has_exam": has_exam }));
    }
    Ok(json!(out))
}

pub async fn create_operation(pool: &PgPool, dept: i64, r: &NewOperationReq) -> AppResult<Value> {
    for (v, f) in [(&r.exam_name, "Name of final exam"), (&r.program, "Program"), (&r.year_sem, "Year / Semester"), (&r.session, "Session")] {
        required(v, f)?;
    }
    let start = parse_date(&r.start_date, "Start date")?;
    let end = parse_date(&r.end_date, "End date")?;
    if end < start {
        return bad("End date must be after the start date");
    }
    let id = op_repo::insert(pool, dept, r, start, end).await?;
    Ok(json!({ "ok": true, "id": id, "message": "Academic operation created" }))
}

pub async fn operation_detail(pool: &PgPool, dept: i64, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let op = own_op(pool, dept, id).await?;
    let dept_teachers: Vec<&Teacher> = refs.teachers().iter().filter(|t| t.department_id == Some(dept)).collect();
    Ok(json!({
        "operation": op,
        "courses": op_repo::courses(pool, id).await?,
        "students": op_repo::students(pool, id).await?,
        "department_teachers": dept_teachers,
    }))
}

pub async fn add_course(pool: &PgPool, dept: i64, op: i64, r: &NewCourseReq) -> AppResult<Value> {
    own_op(pool, dept, op).await?;
    required(&r.code, "Code")?;
    required(&r.title, "Course title")?;
    if !(r.credit > 0.0) {
        return bad("Credit must be greater than 0");
    }
    if !matches!(r.course_type.as_str(), "Theory" | "Lab" | "Viva") {
        return bad("Type must be Theory, Lab or Viva");
    }
    op_repo::insert_course(pool, op, r).await?;
    Ok(ok_msg("Course added"))
}

async fn own_course(pool: &PgPool, dept: i64, id: i64) -> AppResult<Course> {
    let c = op_repo::course(pool, id).await?.ok_or_else(|| not_found("Course"))?;
    own_op(pool, dept, c.operation_id).await?;
    Ok(c)
}

pub async fn set_course_teacher(pool: &PgPool, dept: i64, id: i64, teacher: Option<i64>) -> AppResult<Value> {
    own_course(pool, dept, id).await?;
    if let Some(t) = teacher {
        let refs = Refs::load(pool).await?;
        if refs.teacher(t).and_then(|t| t.department_id) != Some(dept) {
            return bad("The course teacher must belong to this department");
        }
    }
    op_repo::set_course_teacher(pool, id, teacher).await?;
    Ok(ok_msg("Course teacher saved"))
}

pub async fn delete_course(pool: &PgPool, dept: i64, id: i64) -> AppResult<Value> {
    own_course(pool, dept, id).await?;
    op_repo::delete_course(pool, id).await?;
    Ok(ok_msg("Course removed"))
}

pub async fn add_student(pool: &PgPool, dept: i64, op: i64, r: &NewStudentReq) -> AppResult<Value> {
    own_op(pool, dept, op).await?;
    required(&r.registration_no, "Registration no.")?;
    required(&r.name, "Student name")?;
    let refs = Refs::load(pool).await?;
    if !refs.halls().iter().any(|h| h.id == r.hall_id) {
        return bad("Unknown hall");
    }
    if !(0..=100).contains(&r.attendance) {
        return bad("Attendance must be between 0 and 100");
    }
    let gender = match r.gender.as_deref() {
        Some("F") => "F",
        _ => "M",
    };
    op_repo::insert_student(pool, op, r, gender).await?;
    Ok(ok_msg("Student added"))
}

async fn own_student(pool: &PgPool, dept: i64, id: i64) -> AppResult<Student> {
    let s = op_repo::student(pool, id).await?.ok_or_else(|| not_found("Student"))?;
    own_op(pool, dept, s.operation_id).await?;
    Ok(s)
}

pub async fn set_attendance(pool: &PgPool, dept: i64, id: i64, pct: i32) -> AppResult<Value> {
    own_student(pool, dept, id).await?;
    op_repo::set_attendance(pool, id, pct.clamp(0, 100)).await?;
    Ok(ok_msg("Attendance saved"))
}

pub async fn delete_student(pool: &PgPool, dept: i64, id: i64) -> AppResult<Value> {
    own_student(pool, dept, id).await?;
    op_repo::delete_student(pool, id).await?;
    Ok(ok_msg("Student removed"))
}

// ------------------------------------------------------------------ examiner panel

pub async fn panel_sessions(pool: &PgPool, dept: i64) -> AppResult<Value> {
    let counts = panel_repo::member_counts(pool).await?;
    let mut out = vec![];
    for s in panel_repo::sessions(pool).await? {
        let pd = panel_repo::department_row_for(pool, s.id, dept).await?;
        let n = counts.get(&(s.id, dept)).copied().unwrap_or(0);
        out.push(json!({ "session": s, "status": pd.map(|p| p.status), "members": n }));
    }
    Ok(json!(out))
}

fn panel_editable(pd: &Option<PanelDepartment>) -> bool {
    pd.as_ref().map_or(false, |p| matches!(p.status.as_str(), "Pending" | "Returned"))
}

pub async fn panel_detail(pool: &PgPool, dept: i64, sid: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let session = panel_repo::session(pool, sid).await?.ok_or_else(|| not_found("Panel session"))?;
    let pd = panel_repo::department_row_for(pool, sid, dept).await?;
    let members: Vec<PanelMember> =
        panel_repo::members_of_session(pool, sid).await?.into_iter().filter(|m| m.department_id == dept).collect();
    let taken: Vec<i64> = members.iter().map(|m| m.teacher_id).collect();
    let free = |f: &dyn Fn(&Teacher) -> bool| -> Vec<i64> {
        refs.teachers().iter().filter(|t| !taken.contains(&t.id) && f(t)).map(|t| t.id).collect()
    };
    Ok(json!({
        "session": session,
        "panel": pd,
        "editable": panel_editable(&pd),
        "members": members,
        "own": free(&|t| t.department_id == Some(dept)),
        "other": free(&|t| t.department_id.is_some() && t.department_id != Some(dept)),
        "external": free(&|t| t.department_id.is_none()),
    }))
}

async fn editable_panel(pool: &PgPool, dept: i64, sid: i64) -> AppResult<PanelDepartment> {
    let pd = panel_repo::department_row_for(pool, sid, dept).await?;
    if !panel_editable(&pd) {
        return bad("This examiner panel can no longer be changed");
    }
    Ok(pd.unwrap())
}

fn member_type_for(t: &Teacher, dept: i64) -> &'static str {
    match t.department_id {
        Some(d) if d == dept => "Internal (own dept)",
        Some(_) => "Internal (other dept)",
        None => "External",
    }
}

pub async fn add_panel_member(pool: &PgPool, dept: i64, sid: i64, teacher: i64) -> AppResult<Value> {
    editable_panel(pool, dept, sid).await?;
    let refs = Refs::load(pool).await?;
    let t = refs.teacher(teacher).ok_or_else(|| AppError::BadRequest("Select a teacher".into()))?;
    panel_repo::insert_member(pool, sid, dept, teacher, member_type_for(t, dept)).await?;
    Ok(ok_msg("Member added"))
}

pub async fn delete_panel_member(pool: &PgPool, dept: i64, id: i64) -> AppResult<Value> {
    let m = panel_repo::member(pool, id).await?.ok_or_else(|| not_found("Panel member"))?;
    if m.department_id != dept {
        return Err(forbidden());
    }
    editable_panel(pool, dept, m.session_id).await?;
    panel_repo::delete_member(pool, id).await?;
    Ok(ok_msg("Member removed"))
}

pub async fn new_external(pool: &PgPool, dept: i64, sid: i64, r: &NewExternalReq) -> AppResult<Value> {
    editable_panel(pool, dept, sid).await?;
    required(&r.nid, "NID / Passport no.")?;
    required(&r.name, "Full name")?;
    required(&r.designation, "Designation")?;
    required(&r.organization, "University / Organisation")?;
    let mut tx = pool.begin().await?;
    let id = repository::refs::insert_external_teacher(&mut *tx, r).await?;
    panel_repo::insert_member(&mut *tx, sid, dept, id, "External").await?;
    tx.commit().await?;
    Ok(ok_msg("External teacher added"))
}

pub async fn submit_panel(pool: &PgPool, dept: i64, sid: i64) -> AppResult<Value> {
    let pd = editable_panel(pool, dept, sid).await?;
    let n = panel_repo::members_of_session(pool, sid).await?.iter().filter(|m| m.department_id == dept).count();
    if n == 0 {
        return bad("Add at least one member first");
    }
    panel_repo::set_department_status(pool, pd.id, "Submitted", "").await?;
    Ok(ok_msg("Submitted to the Dean"))
}

// ------------------------------------------------------------------ exams & committee

pub async fn exams(pool: &PgPool, dept: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ids = ex_repo::ids_of_department(pool, dept).await?;
    let mut free = vec![];
    for o in op_repo::of_department(pool, dept).await? {
        if ex_repo::id_of_operation(pool, o.id).await?.is_none() {
            free.push(o);
        }
    }
    Ok(json!({ "exams": common::summaries(pool, &refs, &ids).await?, "free_operations": free }))
}

pub async fn create_exam(pool: &PgPool, user: &CurrentUser, dept: i64, op: i64) -> AppResult<Value> {
    own_op(pool, dept, op).await?;
    if ex_repo::id_of_operation(pool, op).await?.is_some() {
        return bad("This academic operation already has an exam");
    }
    let id = ex_repo::insert(pool, op).await?;
    log_action(pool, id, user, "Exam created").await?;
    Ok(json!({ "ok": true, "id": id, "message": "Exam created" }))
}

fn committee_editable(ctx: &ExamCtx) -> bool {
    matches!(ctx.exam.committee_status.as_str(), "Pending" | "Returned")
}

pub async fn committee(pool: &PgPool, dept: i64, id: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ctx = own_exam(pool, dept, id).await?;
    let candidates: Vec<i64> =
        panel_repo::candidates(pool, dept).await?.into_iter().filter(|t| !ctx.is_member(*t)).collect();
    let returned = if ctx.exam.committee_status == "Returned" {
        ctx.logs.iter().rev().find(|l| l.action.contains("Returned")).cloned()
    } else {
        None
    };
    Ok(json!({
        "exam": ctx.summary(&refs, today()),
        "members": common::sorted_members(&ctx),
        "candidates": candidates,
        "problems": ctx.committee_problems(),
        "editable": committee_editable(&ctx),
        "returned": returned,
        "log": ctx.logs,
    }))
}

pub async fn add_committee_member(pool: &PgPool, dept: i64, id: i64, r: &CommitteeMemberReq) -> AppResult<Value> {
    let ctx = own_exam(pool, dept, id).await?;
    if !committee_editable(&ctx) {
        return bad("The committee can no longer be changed");
    }
    if !(1..=4).contains(&r.member_type) {
        return bad("Invalid committee role");
    }
    if !panel_repo::candidates(pool, dept).await?.contains(&r.teacher_id) {
        return bad("Select a teacher from the approved examiner panel");
    }
    if ctx.is_member(r.teacher_id) {
        return bad("This teacher is already on the committee");
    }
    if r.member_type == 1 && ctx.chair().is_some() {
        return bad("There is already a Chairman");
    }
    ex_repo::insert_committee_member(pool, id, r.teacher_id, r.member_type).await?;
    Ok(ok_msg("Member added"))
}

pub async fn delete_committee_member(pool: &PgPool, dept: i64, member: i64) -> AppResult<Value> {
    let m = ex_repo::committee_member(pool, member).await?.ok_or_else(|| not_found("Committee member"))?;
    let ctx = own_exam(pool, dept, m.exam_id).await?;
    if !committee_editable(&ctx) {
        return bad("The committee can no longer be changed");
    }
    ex_repo::delete_committee_member(pool, member).await?;
    Ok(ok_msg("Member removed"))
}

pub async fn forward_committee(pool: &PgPool, user: &CurrentUser, dept: i64, id: i64) -> AppResult<Value> {
    let ctx = own_exam(pool, dept, id).await?;
    if !committee_editable(&ctx) {
        return bad("The committee has already been forwarded");
    }
    let p = ctx.committee_problems();
    if !p.is_empty() {
        return bad(format!("Before forwarding the committee needs {}.", p.join(", ")));
    }
    ex_repo::set_committee_status(pool, id, "Forwarded_to_Dean").await?;
    log_action(pool, id, user, "Committee forwarded to Dean").await?;
    Ok(ok_msg("Forwarded to the Dean"))
}

// ------------------------------------------------------------------ form fill-up (collegiate decision)

pub async fn form_fillup(pool: &PgPool, dept: i64) -> AppResult<Value> {
    let refs = Refs::load(pool).await?;
    let ids = ex_repo::ids_of_department(pool, dept).await?;
    let mut out = vec![];
    for ctx in ex_repo::load_ctxs(pool, &ids).await? {
        if ctx.apps.is_empty() {
            continue;
        }
        let apps: Vec<ApplicationView> = ctx.apps.iter().filter_map(|a| ctx.app_view(&refs, a)).collect();
        out.push(json!({ "exam": ctx.summary(&refs, today()), "applications": apps }));
    }
    Ok(json!(out))
}

pub async fn decide(pool: &PgPool, dept: i64, app_id: i64, status: &str) -> AppResult<Value> {
    if !matches!(status, "Collegiate" | "Non_Collegiate" | "Dis_Collegiate") {
        return bad("Invalid decision");
    }
    let a = repository::applications::by_id(pool, app_id).await?.ok_or_else(|| not_found("Application"))?;
    own_exam(pool, dept, a.exam_id).await?;
    repository::applications::set_dept_decision(pool, a.id, status, rules::fee_after_decision(status, &a.fee_status)).await?;
    Ok(ok_msg("Decision saved"))
}

pub async fn accept_all(pool: &PgPool, dept: i64, exam: i64) -> AppResult<Value> {
    let ctx = own_exam(pool, dept, exam).await?;
    for a in ctx.apps.iter().filter(|a| a.dept_status == "Pending") {
        if let Some(s) = ctx.student(a.student_id) {
            let st = rules::suggest_collegiate(s.attendance);
            repository::applications::set_dept_decision(pool, a.id, st, rules::fee_after_decision(st, &a.fee_status)).await?;
        }
    }
    Ok(ok_msg("Suggestions applied"))
}
