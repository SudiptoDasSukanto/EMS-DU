use std::collections::HashMap;

use chrono::NaiveDate;
use sqlx::{PgExecutor, PgPool};

use crate::{models::*, schema::panel as sql, utils::AppResult};

pub async fn sessions(pool: &PgPool) -> AppResult<Vec<PanelSession>> {
    Ok(sqlx::query_as(sql::SESSIONS).fetch_all(pool).await?)
}
pub async fn session(pool: &PgPool, id: i64) -> AppResult<Option<PanelSession>> {
    Ok(sqlx::query_as(sql::SESSION_BY_ID).bind(id).fetch_optional(pool).await?)
}
pub async fn year_exists(pool: &PgPool, year: i32) -> AppResult<bool> {
    let r: (bool,) = sqlx::query_as(sql::SESSION_YEAR_EXISTS).bind(year).fetch_one(pool).await?;
    Ok(r.0)
}
pub async fn deactivate_all<'e>(db: impl PgExecutor<'e>) -> AppResult<()> {
    sqlx::query(sql::DEACTIVATE_ALL_SESSIONS).execute(db).await?;
    Ok(())
}
pub async fn insert_session<'e>(db: impl PgExecutor<'e>, year: i32, start: NaiveDate, active: bool) -> AppResult<i64> {
    let r: (i64,) = sqlx::query_as(sql::INSERT_SESSION).bind(year).bind(start).bind(active).fetch_one(db).await?;
    Ok(r.0)
}
pub async fn insert_faculty_rows<'e>(db: impl PgExecutor<'e>, session: i64) -> AppResult<()> {
    sqlx::query(sql::INSERT_FACULTY_ROWS).bind(session).execute(db).await?;
    Ok(())
}
pub async fn insert_department_rows<'e>(db: impl PgExecutor<'e>, session: i64) -> AppResult<()> {
    sqlx::query(sql::INSERT_DEPARTMENT_ROWS).bind(session).execute(db).await?;
    Ok(())
}

pub async fn faculty_rows(pool: &PgPool) -> AppResult<Vec<PanelFaculty>> {
    Ok(sqlx::query_as(sql::FACULTY_ROWS).fetch_all(pool).await?)
}
pub async fn faculty_row(pool: &PgPool, id: i64) -> AppResult<Option<PanelFaculty>> {
    Ok(sqlx::query_as(sql::FACULTY_ROW_BY_ID).bind(id).fetch_optional(pool).await?)
}
pub async fn set_dean_status(pool: &PgPool, id: i64, status: &str) -> AppResult<()> {
    sqlx::query(sql::SET_DEAN_STATUS).bind(id).bind(status).execute(pool).await?;
    Ok(())
}
pub async fn set_eco_status(pool: &PgPool, id: i64, status: &str) -> AppResult<()> {
    sqlx::query(sql::SET_ECO_STATUS).bind(id).bind(status).execute(pool).await?;
    Ok(())
}

pub async fn department_rows(pool: &PgPool) -> AppResult<Vec<PanelDepartment>> {
    Ok(sqlx::query_as(sql::DEPARTMENT_ROWS).fetch_all(pool).await?)
}
pub async fn department_row(pool: &PgPool, id: i64) -> AppResult<Option<PanelDepartment>> {
    Ok(sqlx::query_as(sql::DEPARTMENT_ROW_BY_ID).bind(id).fetch_optional(pool).await?)
}
pub async fn department_row_for(pool: &PgPool, session: i64, dept: i64) -> AppResult<Option<PanelDepartment>> {
    Ok(sqlx::query_as(sql::DEPARTMENT_ROW_FOR).bind(session).bind(dept).fetch_optional(pool).await?)
}
pub async fn set_department_status(pool: &PgPool, id: i64, status: &str, note: &str) -> AppResult<()> {
    sqlx::query(sql::SET_DEPARTMENT_STATUS).bind(id).bind(status).bind(note).execute(pool).await?;
    Ok(())
}

pub async fn members_of_session(pool: &PgPool, session: i64) -> AppResult<Vec<PanelMember>> {
    Ok(sqlx::query_as(sql::MEMBERS_OF_SESSION).bind(session).fetch_all(pool).await?)
}
pub async fn member(pool: &PgPool, id: i64) -> AppResult<Option<PanelMember>> {
    Ok(sqlx::query_as(sql::MEMBER_BY_ID).bind(id).fetch_optional(pool).await?)
}
/// (session, department) -> number of members
pub async fn member_counts(pool: &PgPool) -> AppResult<HashMap<(i64, i64), i64>> {
    let rows: Vec<CountRow> = sqlx::query_as(sql::MEMBER_COUNTS).fetch_all(pool).await?;
    Ok(rows.into_iter().map(|r| ((r.key1, r.key2), r.n)).collect())
}
pub async fn insert_member<'e>(db: impl PgExecutor<'e>, session: i64, dept: i64, teacher: i64, member_type: &str) -> AppResult<i64> {
    let r: (i64,) = sqlx::query_as(sql::INSERT_MEMBER).bind(session).bind(dept).bind(teacher).bind(member_type).fetch_one(db).await?;
    Ok(r.0)
}
pub async fn delete_member(pool: &PgPool, id: i64) -> AppResult<()> {
    sqlx::query(sql::DELETE_MEMBER).bind(id).execute(pool).await?;
    Ok(())
}

pub async fn candidates(pool: &PgPool, dept: i64) -> AppResult<Vec<i64>> {
    let rows: Vec<(i64,)> = sqlx::query_as(sql::PANEL_CANDIDATES).bind(dept).fetch_all(pool).await?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}
pub async fn department_has_approved_panel(pool: &PgPool, dept: i64) -> AppResult<bool> {
    let r: (bool,) = sqlx::query_as(sql::DEPARTMENT_HAS_APPROVED_PANEL).bind(dept).fetch_one(pool).await?;
    Ok(r.0)
}
