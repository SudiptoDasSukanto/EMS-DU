use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use sqlx::{PgExecutor, PgPool};

use crate::{
    models::*,
    repository::{applications, operations, panel},
    schema::{exams as sql, refs as ref_sql},
    utils::{not_found, AppResult},
};

// ------------------------------------------------------------ loading

pub async fn exam(pool: &PgPool, id: i64) -> AppResult<Option<Exam>> {
    Ok(sqlx::query_as(sql::EXAM_BY_ID).bind(id).fetch_optional(pool).await?)
}

async fn ids(pool: &PgPool, query: &str, bind: Option<i64>) -> AppResult<Vec<i64>> {
    let q = sqlx::query_as::<_, (i64,)>(query);
    let q = match bind {
        Some(b) => q.bind(b),
        None => q,
    };
    Ok(q.fetch_all(pool).await?.into_iter().map(|r| r.0).collect())
}
pub async fn all_ids(pool: &PgPool) -> AppResult<Vec<i64>> {
    ids(pool, sql::EXAM_IDS_ALL, None).await
}
pub async fn ids_of_department(pool: &PgPool, dept: i64) -> AppResult<Vec<i64>> {
    ids(pool, sql::EXAM_IDS_OF_DEPARTMENT, Some(dept)).await
}
pub async fn ids_of_faculty(pool: &PgPool, fac: i64) -> AppResult<Vec<i64>> {
    ids(pool, sql::EXAM_IDS_OF_FACULTY, Some(fac)).await
}
pub async fn ids_with_applications(pool: &PgPool) -> AppResult<Vec<i64>> {
    ids(pool, sql::EXAM_IDS_WITH_APPLICATIONS, None).await
}
pub async fn chair_ids(pool: &PgPool, teacher: i64) -> AppResult<Vec<i64>> {
    ids(pool, sql::CHAIR_EXAM_IDS, Some(teacher)).await
}
pub async fn tabulator_ids(pool: &PgPool, teacher: i64) -> AppResult<Vec<i64>> {
    ids(pool, sql::TABULATOR_EXAM_IDS, Some(teacher)).await
}
pub async fn id_of_operation(pool: &PgPool, op: i64) -> AppResult<Option<i64>> {
    Ok(sqlx::query_as::<_, (i64,)>(sql::EXAM_ID_OF_OPERATION).bind(op).fetch_optional(pool).await?.map(|r| r.0))
}

/// Loads the full context of one exam (see models::ExamCtx).
pub async fn load_ctx(pool: &PgPool, id: i64) -> AppResult<ExamCtx> {
    let exam = exam(pool, id).await?.ok_or_else(|| not_found("Exam"))?;
    let op = operations::by_id(pool, exam.operation_id).await?.ok_or_else(|| not_found("Academic operation"))?;
    let dept: Department = sqlx::query_as(ref_sql::DEPARTMENT_BY_ID).bind(op.department_id).fetch_one(pool).await?;

    let heads: Vec<TemplateHeadRow> = sqlx::query_as(sql::TEMPLATE_HEADS_OF_EXAM).bind(id).fetch_all(pool).await?;
    let mut templates: Vec<Template> = Vec::new();
    for h in heads {
        let head = Head { name: h.name, marks: h.marks, provider: h.provider };
        match templates.iter_mut().find(|t| t.course_id == h.course_id) {
            Some(t) => t.heads.push(head),
            None => templates.push(Template { course_id: h.course_id, heads: vec![head] }),
        }
    }

    let marks: Vec<MarkRow> = sqlx::query_as(sql::MARKS_OF_EXAM).bind(id).fetch_all(pool).await?;
    let script: Vec<ScriptMarkRow> = sqlx::query_as(sql::SCRIPT_MARKS_OF_EXAM).bind(id).fetch_all(pool).await?;
    let subs: Vec<SubmissionRow> = sqlx::query_as(sql::SUBMISSIONS_OF_EXAM).bind(id).fetch_all(pool).await?;

    Ok(ExamCtx {
        courses: operations::courses(pool, op.id).await?,
        students: operations::students(pool, op.id).await?,
        apps: applications::of_exam(pool, id).await?,
        committee: committee(pool, id).await?,
        routines: sqlx::query_as(sql::ROUTINES_OF_EXAM).bind(id).fetch_all(pool).await?,
        invigilators: sqlx::query_as(sql::INVIGILATORS_OF_EXAM).bind(id).fetch_all(pool).await?,
        examiners: sqlx::query_as(sql::EXAMINERS_OF_EXAM).bind(id).fetch_all(pool).await?,
        topsheets: sqlx::query_as(sql::TOPSHEETS_OF_EXAM).bind(id).fetch_all(pool).await?,
        templates,
        marks: marks.into_iter().map(|m| ((m.course_id, m.student_id, m.head_index), m.value)).collect::<HashMap<_, _>>(),
        script_marks: script.into_iter().map(|m| ((m.topsheet_id, m.student_id), m.value)).collect::<HashMap<_, _>>(),
        submissions: subs.into_iter().map(|s| (s.provider, s.course_id)).collect::<HashSet<_>>(),
        logs: sqlx::query_as(sql::LOGS_OF_EXAM).bind(id).fetch_all(pool).await?,
        panel_ok: panel::department_has_approved_panel(pool, op.department_id).await?,
        exam,
        op,
        dept,
    })
}

pub async fn load_ctxs(pool: &PgPool, ids: &[i64]) -> AppResult<Vec<ExamCtx>> {
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        out.push(load_ctx(pool, *id).await?);
    }
    Ok(out)
}

pub async fn committee(pool: &PgPool, exam: i64) -> AppResult<Vec<CommitteeMember>> {
    Ok(sqlx::query_as(sql::COMMITTEE_OF_EXAM).bind(exam).fetch_all(pool).await?)
}
pub async fn committee_member(pool: &PgPool, id: i64) -> AppResult<Option<CommitteeMember>> {
    Ok(sqlx::query_as(sql::COMMITTEE_MEMBER_BY_ID).bind(id).fetch_optional(pool).await?)
}
pub async fn invigilators_of_teacher(pool: &PgPool, teacher: i64) -> AppResult<Vec<Invigilator>> {
    Ok(sqlx::query_as(sql::INVIGILATORS_OF_TEACHER).bind(teacher).fetch_all(pool).await?)
}
pub async fn topsheets_of_teacher(pool: &PgPool, teacher: i64) -> AppResult<Vec<Topsheet>> {
    Ok(sqlx::query_as(sql::TOPSHEETS_OF_TEACHER).bind(teacher).fetch_all(pool).await?)
}
pub async fn topsheet(pool: &PgPool, id: i64) -> AppResult<Option<Topsheet>> {
    Ok(sqlx::query_as(sql::TOPSHEET_BY_ID).bind(id).fetch_optional(pool).await?)
}

// ------------------------------------------------------------ writes

async fn exec<'e>(db: impl PgExecutor<'e>, q: sqlx::query::Query<'_, sqlx::Postgres, sqlx::postgres::PgArguments>) -> AppResult<()> {
    q.execute(db).await?;
    Ok(())
}

pub async fn insert<'e>(db: impl PgExecutor<'e>, op: i64) -> AppResult<i64> {
    let r: (i64,) = sqlx::query_as(sql::INSERT_EXAM).bind(op).fetch_one(db).await?;
    Ok(r.0)
}
pub async fn set_committee_status<'e>(db: impl PgExecutor<'e>, id: i64, s: &str) -> AppResult<()> {
    exec(db, sqlx::query(sql::SET_COMMITTEE_STATUS).bind(id).bind(s.to_string())).await
}
pub async fn set_routine_status<'e>(db: impl PgExecutor<'e>, id: i64, s: &str) -> AppResult<()> {
    exec(db, sqlx::query(sql::SET_ROUTINE_STATUS).bind(id).bind(s.to_string())).await
}
pub async fn approve_routine<'e>(db: impl PgExecutor<'e>, id: i64, venue: &str) -> AppResult<()> {
    exec(db, sqlx::query(sql::APPROVE_ROUTINE).bind(id).bind(venue.to_string())).await
}
pub async fn set_ff_status<'e>(db: impl PgExecutor<'e>, id: i64, s: &str) -> AppResult<()> {
    exec(db, sqlx::query(sql::SET_FF_STATUS).bind(id).bind(s.to_string())).await
}
pub async fn set_ff_window<'e>(db: impl PgExecutor<'e>, id: i64, start: NaiveDate, close: NaiveDate) -> AppResult<()> {
    exec(db, sqlx::query(sql::SET_FF_WINDOW).bind(id).bind(start).bind(close)).await
}
pub async fn set_template_status<'e>(db: impl PgExecutor<'e>, id: i64, s: &str) -> AppResult<()> {
    exec(db, sqlx::query(sql::SET_TEMPLATE_STATUS).bind(id).bind(s.to_string())).await
}
pub async fn open_ie<'e>(db: impl PgExecutor<'e>, id: i64, start: NaiveDate, end: NaiveDate) -> AppResult<()> {
    exec(db, sqlx::query(sql::OPEN_IE_WINDOW).bind(id).bind(start).bind(end)).await
}
pub async fn close_ie<'e>(db: impl PgExecutor<'e>, id: i64) -> AppResult<()> {
    exec(db, sqlx::query(sql::CLOSE_IE_WINDOW).bind(id)).await
}
pub async fn set_result_status<'e>(db: impl PgExecutor<'e>, id: i64, s: &str) -> AppResult<()> {
    exec(db, sqlx::query(sql::SET_RESULT_STATUS).bind(id).bind(s.to_string())).await
}

pub async fn add_log<'e>(db: impl PgExecutor<'e>, exam: i64, at: NaiveDate, by: &str, action: &str) -> AppResult<()> {
    exec(db, sqlx::query(sql::INSERT_LOG).bind(exam).bind(at).bind(by.to_string()).bind(action.to_string())).await
}

pub async fn insert_committee_member<'e>(db: impl PgExecutor<'e>, exam: i64, teacher: i64, t: i16) -> AppResult<()> {
    exec(db, sqlx::query(sql::INSERT_COMMITTEE_MEMBER).bind(exam).bind(teacher).bind(t)).await
}
pub async fn delete_committee_member<'e>(db: impl PgExecutor<'e>, id: i64) -> AppResult<()> {
    exec(db, sqlx::query(sql::DELETE_COMMITTEE_MEMBER).bind(id)).await
}

pub async fn delete_routines<'e>(db: impl PgExecutor<'e>, exam: i64) -> AppResult<()> {
    exec(db, sqlx::query(sql::DELETE_ROUTINES_OF_EXAM).bind(exam)).await
}
pub async fn insert_routine<'e>(db: impl PgExecutor<'e>, exam: i64, course: i64, date: NaiveDate, time: &str, hours: i32) -> AppResult<()> {
    exec(db, sqlx::query(sql::INSERT_ROUTINE).bind(exam).bind(course).bind(date).bind(time.to_string()).bind(hours)).await
}
pub async fn update_routine<'e>(db: impl PgExecutor<'e>, exam: i64, course: i64, date: NaiveDate, time: &str, hours: i32) -> AppResult<()> {
    exec(db, sqlx::query(sql::UPDATE_ROUTINE).bind(exam).bind(course).bind(date).bind(time.to_string()).bind(hours)).await
}

pub async fn insert_invigilator<'e>(db: impl PgExecutor<'e>, exam: i64, course: i64, teacher: i64, chief: bool) -> AppResult<()> {
    exec(db, sqlx::query(sql::INSERT_INVIGILATOR).bind(exam).bind(course).bind(teacher).bind(chief)).await
}
pub async fn delete_invigilator<'e>(db: impl PgExecutor<'e>, id: i64) -> AppResult<()> {
    exec(db, sqlx::query(sql::DELETE_INVIGILATOR).bind(id)).await
}
/// makes `chief_id` the only chief invigilator of (exam, course)
pub async fn set_chief_only<'e>(db: impl PgExecutor<'e>, exam: i64, course: i64, chief_id: i64) -> AppResult<()> {
    exec(db, sqlx::query(sql::SET_CHIEF_ONLY).bind(exam).bind(course).bind(chief_id)).await
}

pub async fn delete_examiner_slot<'e>(db: impl PgExecutor<'e>, exam: i64, course: i64, role: &str) -> AppResult<()> {
    exec(db, sqlx::query(sql::DELETE_EXAMINER_SLOT).bind(exam).bind(course).bind(role.to_string())).await
}
pub async fn insert_examiner<'e>(db: impl PgExecutor<'e>, exam: i64, course: i64, role: &str, teacher: i64) -> AppResult<()> {
    exec(db, sqlx::query(sql::INSERT_EXAMINER).bind(exam).bind(course).bind(role.to_string()).bind(teacher)).await
}
pub async fn delete_topsheet_slot<'e>(db: impl PgExecutor<'e>, exam: i64, course: i64, role: &str) -> AppResult<()> {
    exec(db, sqlx::query(sql::DELETE_TOPSHEET_SLOT).bind(exam).bind(course).bind(role.to_string())).await
}
pub async fn insert_topsheet<'e>(db: impl PgExecutor<'e>, exam: i64, course: i64, role: &str, teacher: i64) -> AppResult<()> {
    exec(db, sqlx::query(sql::INSERT_TOPSHEET).bind(exam).bind(course).bind(role.to_string()).bind(teacher)).await
}
pub async fn hand_over_topsheet<'e>(db: impl PgExecutor<'e>, id: i64, on: NaiveDate) -> AppResult<()> {
    exec(db, sqlx::query(sql::HAND_OVER_TOPSHEET).bind(id).bind(on)).await
}
pub async fn set_topsheet_status<'e>(db: impl PgExecutor<'e>, id: i64, s: &str, finalized_on: Option<NaiveDate>) -> AppResult<()> {
    exec(db, sqlx::query(sql::SET_TOPSHEET_STATUS).bind(id).bind(s.to_string()).bind(finalized_on)).await
}

pub async fn upsert_template<'e>(db: impl PgExecutor<'e>, exam: i64, course: i64) -> AppResult<i64> {
    let r: (i64,) = sqlx::query_as(sql::UPSERT_TEMPLATE).bind(exam).bind(course).fetch_one(db).await?;
    Ok(r.0)
}
pub async fn delete_template_heads<'e>(db: impl PgExecutor<'e>, template: i64) -> AppResult<()> {
    exec(db, sqlx::query(sql::DELETE_TEMPLATE_HEADS).bind(template)).await
}
pub async fn insert_template_head<'e>(db: impl PgExecutor<'e>, template: i64, pos: i32, h: &Head) -> AppResult<()> {
    exec(
        db,
        sqlx::query(sql::INSERT_TEMPLATE_HEAD).bind(template).bind(pos).bind(h.name.clone()).bind(h.marks).bind(h.provider.clone()),
    )
    .await
}

pub async fn upsert_mark<'e>(db: impl PgExecutor<'e>, exam: i64, course: i64, student: i64, idx: i32, v: f64) -> AppResult<()> {
    exec(db, sqlx::query(sql::UPSERT_MARK).bind(exam).bind(course).bind(student).bind(idx).bind(v)).await
}
pub async fn delete_mark<'e>(db: impl PgExecutor<'e>, exam: i64, course: i64, student: i64, idx: i32) -> AppResult<()> {
    exec(db, sqlx::query(sql::DELETE_MARK).bind(exam).bind(course).bind(student).bind(idx)).await
}
pub async fn upsert_script_mark<'e>(db: impl PgExecutor<'e>, ts: i64, student: i64, v: f64) -> AppResult<()> {
    exec(db, sqlx::query(sql::UPSERT_SCRIPT_MARK).bind(ts).bind(student).bind(v)).await
}
pub async fn delete_script_mark<'e>(db: impl PgExecutor<'e>, ts: i64, student: i64) -> AppResult<()> {
    exec(db, sqlx::query(sql::DELETE_SCRIPT_MARK).bind(ts).bind(student)).await
}
pub async fn insert_submission<'e>(db: impl PgExecutor<'e>, exam: i64, course: i64, provider: &str) -> AppResult<()> {
    exec(db, sqlx::query(sql::INSERT_SUBMISSION).bind(exam).bind(course).bind(provider.to_string())).await
}
