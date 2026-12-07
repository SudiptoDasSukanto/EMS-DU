use sqlx::PgPool;

use crate::{models::*, schema::users as sql, utils::AppResult};

pub async fn find_current(pool: &PgPool, id: i64) -> AppResult<Option<CurrentUser>> {
    Ok(sqlx::query_as(sql::FIND_CURRENT).bind(id).fetch_optional(pool).await?)
}

/// (user id, bcrypt hash)
pub async fn password_hash(pool: &PgPool, username: &str) -> AppResult<Option<(i64, String)>> {
    Ok(sqlx::query_as(sql::PASSWORD_HASH_BY_USERNAME).bind(username).fetch_optional(pool).await?)
}

pub async fn list(pool: &PgPool) -> AppResult<Vec<UserListItem>> {
    Ok(sqlx::query_as(sql::LIST).fetch_all(pool).await?)
}
