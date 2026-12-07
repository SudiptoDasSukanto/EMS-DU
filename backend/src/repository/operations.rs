use std::collections::HashMap;

use chrono::NaiveDate;
use sqlx::PgPool;

use crate::{models::*, schema::operations as sql, utils::AppResult};

pub async fn of_department(pool: &PgPool, dept: i64) -> AppResult<Vec<Operation>> {
    Ok(sqlx::query_as(sql::OPS_OF_DEPARTMENT).bind(dept).fetch_all(pool).await?)
}
pub async fn by_id(pool: &PgPool, id: i64) -> AppResult<Option<Operation>> {
    Ok(sqlx::query_as(sql::OP_BY_ID).bind(id).fetch_optional(pool).await?)
}
/// operation id -> (courses, students)
pub async fn counts(pool: &PgPool, dept: i64) -> AppResult<HashMap<i64, (i64, i64)>> {
    let rows: Vec<CountRow> = sqlx::query_as(sql::OP_COUNTS).bind(dept).fetch_all(pool).await?;
    Ok(rows.into_iter().map(|r| (r.key1, (r.key2, r.n))).collect())
}
#[allow(clippy::too_many_arguments)]
pub async fn insert(
    pool: &PgPool,
    dept: i64,
    r: &NewOperationReq,
    start: NaiveDate,
    end: NaiveDate,
) -> AppResult<i64> {
    let id: (i64,) = sqlx::query_as(sql::INSERT_OP)
        .bind(dept)
        .bind(r.exam_name.trim())
        .bind(r.exam_year)
        .bind(r.program.trim())
        .bind(r.year_sem.trim())
        .bind(r.session.trim())
        .bind(start)
        .bind(end)
        .fetch_one(pool)
        .await?;
    Ok(id.0)
}

pub async fn courses(pool: &PgPool, op: i64) -> AppResult<Vec<Course>> {
    Ok(sqlx::query_as(sql::COURSES_OF_OP).bind(op).fetch_all(pool).await?)
}
pub async fn course(pool: &PgPool, id: i64) -> AppResult<Option<Course>> {
    Ok(sqlx::query_as(sql::COURSE_BY_ID).bind(id).fetch_optional(pool).await?)
}
pub async fn courses_of_teacher_with_exam(pool: &PgPool, teacher: i64) -> AppResult<Vec<Course>> {
    Ok(sqlx::query_as(sql::COURSES_OF_TEACHER_WITH_EXAM).bind(teacher).fetch_all(pool).await?)
}
pub async fn insert_course(pool: &PgPool, op: i64, r: &NewCourseReq) -> AppResult<i64> {
    let id: (i64,) = sqlx::query_as(sql::INSERT_COURSE)
        .bind(op)
        .bind(r.code.trim())
        .bind(r.title.trim())
        .bind(r.credit)
        .bind(&r.course_type)
        .fetch_one(pool)
        .await?;
    Ok(id.0)
}
pub async fn set_course_teacher(pool: &PgPool, id: i64, teacher: Option<i64>) -> AppResult<()> {
    sqlx::query(sql::SET_COURSE_TEACHER).bind(id).bind(teacher).execute(pool).await?;
    Ok(())
}
pub async fn delete_course(pool: &PgPool, id: i64) -> AppResult<()> {
    sqlx::query(sql::DELETE_COURSE).bind(id).execute(pool).await?;
    Ok(())
}

pub async fn students(pool: &PgPool, op: i64) -> AppResult<Vec<Student>> {
    Ok(sqlx::query_as(sql::STUDENTS_OF_OP).bind(op).fetch_all(pool).await?)
}
pub async fn student(pool: &PgPool, id: i64) -> AppResult<Option<Student>> {
    Ok(sqlx::query_as(sql::STUDENT_BY_ID).bind(id).fetch_optional(pool).await?)
}
pub async fn insert_student(pool: &PgPool, op: i64, r: &NewStudentReq, gender: &str) -> AppResult<i64> {
    let id: (i64,) = sqlx::query_as(sql::INSERT_STUDENT)
        .bind(op)
        .bind(r.registration_no.trim())
        .bind(r.name.trim())
        .bind(gender)
        .bind(r.hall_id)
        .bind(r.attendance)
        .fetch_one(pool)
        .await?;
    Ok(id.0)
}
pub async fn set_attendance(pool: &PgPool, id: i64, pct: i32) -> AppResult<()> {
    sqlx::query(sql::SET_ATTENDANCE).bind(id).bind(pct).execute(pool).await?;
    Ok(())
}
pub async fn delete_student(pool: &PgPool, id: i64) -> AppResult<()> {
    sqlx::query(sql::DELETE_STUDENT).bind(id).execute(pool).await?;
    Ok(())
}
