//! /api/hall/* – hall provost office.

use actix_web::{web, HttpResponse};

use super::{ok, Db};
use crate::{models::*, services::hall as svc, utils::AppResult};

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/applications", web::get().to(applications))
        .route("/applications/{id}/decision", web::post().to(decide))
        .route("/exams/{id}/approve-all", web::post().to(approve_all))
        .route("/admit-cards", web::get().to(admit_cards));
}

async fn applications(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::applications(&pool, u.require_hall()?).await?)
}
async fn decide(pool: Db, u: CurrentUser, id: web::Path<i64>, b: web::Json<StatusReq>) -> AppResult<HttpResponse> {
    ok(svc::decide(&pool, u.require_hall()?, *id, &b.status).await?)
}
async fn approve_all(pool: Db, u: CurrentUser, id: web::Path<i64>) -> AppResult<HttpResponse> {
    ok(svc::approve_all(&pool, u.require_hall()?, *id).await?)
}
async fn admit_cards(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::admit_cards(&pool, u.require_hall()?).await?)
}
