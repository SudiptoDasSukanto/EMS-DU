//! /api/dean/* – Dean.

use actix_web::{web, HttpResponse};

use super::{ok, Db};
use crate::{models::*, services::dean as svc, utils::AppResult};

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/dashboard", web::get().to(dashboard))
        .route("/panel", web::get().to(panel))
        .route("/panel-departments/{id}/approve", web::post().to(approve))
        .route("/panel-departments/{id}/reopen", web::post().to(reopen))
        .route("/panel-departments/{id}/return", web::post().to(return_panel))
        .route("/panel-faculty/{id}/forward", web::post().to(forward_faculty))
        .route("/committees", web::get().to(committees))
        .route("/committees/{id}/recommend", web::post().to(recommend))
        .route("/committees/{id}/ac-decision", web::post().to(ac_decision));
}

type P = web::Path<i64>;

async fn dashboard(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::dashboard(&pool, u.require_dean()?).await?)
}
async fn panel(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::panel(&pool, u.require_dean()?).await?)
}
async fn approve(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    ok(svc::approve_department_panel(&pool, u.require_dean()?, *id).await?)
}
async fn reopen(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    ok(svc::reopen_department_panel(&pool, u.require_dean()?, *id).await?)
}
async fn return_panel(pool: Db, u: CurrentUser, id: P, b: web::Json<NoteReq>) -> AppResult<HttpResponse> {
    ok(svc::return_department_panel(&pool, u.require_dean()?, *id, &b.note).await?)
}
async fn forward_faculty(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    ok(svc::forward_faculty_panel(&pool, u.require_dean()?, *id).await?)
}
async fn committees(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::committees(&pool, u.require_dean()?).await?)
}
async fn recommend(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    ok(svc::recommend(&pool, &u, u.require_dean()?, *id).await?)
}
async fn ac_decision(pool: Db, u: CurrentUser, id: P, b: web::Json<AcDecisionReq>) -> AppResult<HttpResponse> {
    ok(svc::ac_decision(&pool, &u, u.require_dean()?, *id, &b).await?)
}
