//! /api/eco/* – Exam Controller Office.

use actix_web::{web, HttpResponse};

use super::{ok, Db};
use crate::{models::*, services::eco as svc, utils::AppResult};

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/dashboard", web::get().to(dashboard))
        .route("/panel", web::get().to(panel))
        .route("/panel-sessions", web::post().to(create_session))
        .route("/panel-faculty/{id}/approve", web::post().to(approve_faculty))
        .route("/committees", web::get().to(committees))
        .route("/committees/{id}/approve", web::post().to(approve_committee))
        .route("/routines", web::get().to(routines))
        .route("/routines/{id}", web::post().to(decide_routine))
        .route("/form-fillup", web::get().to(form_fillups))
        .route("/form-fillup/{id}", web::post().to(set_ff_window))
        .route("/students", web::get().to(students))
        .route("/applications/{id}/fee", web::post().to(record_fee))
        .route("/sheets", web::get().to(sheets))
        .route("/sheets/{id}", web::get().to(sheet))
        .route("/results", web::get().to(results))
        .route("/results/{id}/publish", web::post().to(publish));
}

type P = web::Path<i64>;

async fn dashboard(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::dashboard(&pool).await?)
}
async fn panel(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::panel(&pool).await?)
}
async fn create_session(pool: Db, u: CurrentUser, b: web::Json<NewSessionReq>) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::create_session(&pool, &b).await?)
}
async fn approve_faculty(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::approve_faculty_panel(&pool, *id).await?)
}
async fn committees(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::committees(&pool).await?)
}
async fn approve_committee(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::approve_committee(&pool, &u, *id).await?)
}
async fn routines(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::routines(&pool).await?)
}
async fn decide_routine(pool: Db, u: CurrentUser, id: P, b: web::Json<EcoRoutineReq>) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::decide_routine(&pool, &u, *id, &b).await?)
}
async fn form_fillups(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::form_fillups(&pool).await?)
}
async fn set_ff_window(pool: Db, u: CurrentUser, id: P, b: web::Json<FfWindowReq>) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::set_ff_window(&pool, &u, *id, &b).await?)
}
async fn students(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::students(&pool).await?)
}
async fn record_fee(pool: Db, u: CurrentUser, id: P, b: web::Json<FeeReq>) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::record_fee(&pool, *id, &b).await?)
}
async fn sheets(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::sheets(&pool).await?)
}
async fn sheet(pool: Db, u: CurrentUser, id: P, q: web::Query<SheetQuery>) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::sheet(&pool, *id, &q.kind).await?)
}
async fn results(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::results(&pool).await?)
}
async fn publish(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    u.require_eco()?;
    ok(svc::publish(&pool, &u, *id).await?)
}
