//! /api/student/* – students.

use actix_web::{web, HttpResponse};

use super::{ok, Db};
use crate::{models::*, services::student as svc, utils::AppResult};

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/dashboard", web::get().to(dashboard))
        .route("/apply/{exam}", web::get().to(apply_form))
        .route("/apply/{exam}", web::post().to(apply))
        .route("/result/{exam}", web::get().to(result));
}

async fn dashboard(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::dashboard(&pool, u.require_student()?).await?)
}
async fn apply_form(pool: Db, u: CurrentUser, id: web::Path<i64>) -> AppResult<HttpResponse> {
    ok(svc::apply_form(&pool, u.require_student()?, *id).await?)
}
async fn apply(pool: Db, u: CurrentUser, id: web::Path<i64>) -> AppResult<HttpResponse> {
    ok(svc::apply(&pool, u.require_student()?, *id).await?)
}
async fn result(pool: Db, u: CurrentUser, id: web::Path<i64>) -> AppResult<HttpResponse> {
    ok(svc::result(&pool, u.require_student()?, *id).await?)
}
