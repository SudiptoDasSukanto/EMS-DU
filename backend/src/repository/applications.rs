use chrono::NaiveDate;
use sqlx::PgPool;

use crate::{models::*, schema::applications as sql, utils::AppResult};

pub async fn of_exam(pool: &PgPool, exam: i64) -> AppResult<Vec<Application>> {
    Ok(sqlx::query_as(sql::APPS_OF_EXAM).bind(exam).fetch_all(pool).await?)
}
pub async fn by_id(pool: &PgPool, id: i64) -> AppResult<Option<Application>> {
    Ok(sqlx::query_as(sql::APP_BY_ID).bind(id).fetch_optional(pool).await?)
}
pub async fn of_hall(pool: &PgPool, hall: i64) -> AppResult<Vec<Application>> {
    Ok(sqlx::query_as(sql::APPS_OF_HALL).bind(hall).fetch_all(pool).await?)
}
pub async fn insert(pool: &PgPool, exam: i64, student: i64, applied_at: NaiveDate) -> AppResult<i64> {
    let r: (i64,) = sqlx::query_as(sql::INSERT_APP).bind(exam).bind(student).bind(applied_at).fetch_one(pool).await?;
    Ok(r.0)
}
pub async fn set_dept_decision(pool: &PgPool, id: i64, dept_status: &str, fee_status: &str) -> AppResult<()> {
    sqlx::query(sql::SET_DEPT_DECISION).bind(id).bind(dept_status).bind(fee_status).execute(pool).await?;
    Ok(())
}
pub async fn set_hall_status(pool: &PgPool, id: i64, status: &str) -> AppResult<()> {
    sqlx::query(sql::SET_HALL_STATUS).bind(id).bind(status).execute(pool).await?;
    Ok(())
}
pub async fn approve_all_hall_pending(pool: &PgPool, exam: i64, hall: i64) -> AppResult<()> {
    sqlx::query(sql::APPROVE_ALL_HALL_PENDING).bind(exam).bind(hall).execute(pool).await?;
    Ok(())
}
pub async fn set_fee_paid(pool: &PgPool, id: i64, on: NaiveDate, receipt: &str) -> AppResult<()> {
    sqlx::query(sql::SET_FEE_PAID).bind(id).bind(on).bind(receipt).execute(pool).await?;
    Ok(())
}
