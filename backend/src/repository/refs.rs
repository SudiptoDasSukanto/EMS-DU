use sqlx::{PgExecutor, PgPool};

use crate::{models::*, schema::refs as sql, utils::AppResult};

pub struct RefData {
    pub faculties: Vec<Faculty>,
    pub departments: Vec<Department>,
    pub halls: Vec<Hall>,
    pub teachers: Vec<Teacher>,
}

pub async fn load(pool: &PgPool) -> AppResult<RefData> {
    Ok(RefData {
        faculties: sqlx::query_as(sql::FACULTIES).fetch_all(pool).await?,
        departments: sqlx::query_as(sql::DEPARTMENTS).fetch_all(pool).await?,
        halls: sqlx::query_as(sql::HALLS).fetch_all(pool).await?,
        teachers: sqlx::query_as(sql::TEACHERS).fetch_all(pool).await?,
    })
}

pub async fn insert_external_teacher<'e>(db: impl PgExecutor<'e>, r: &NewExternalReq) -> AppResult<i64> {
    let id: (i64,) = sqlx::query_as(sql::INSERT_EXTERNAL_TEACHER)
        .bind(r.name.trim())
        .bind(r.designation.trim())
        .bind(r.organization.trim())
        .bind(r.nid.trim())
        .bind(r.mobile.as_deref().map(str::trim).filter(|s| !s.is_empty()))
        .bind(r.email.as_deref().map(str::trim).filter(|s| !s.is_empty()))
        .fetch_one(db)
        .await?;
    Ok(id.0)
}
