use actix_web::{web, HttpResponse};

use super::{ok, Db};
use crate::{
    models::*,
    services::{common as svc, dean},
    utils::AppResult,
};

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/refs", web::get().to(refs))
        .route("/flow", web::get().to(flow_list))
        .route("/flow/{id}", web::get().to(flow_detail))
        .route("/exams/{id}/tabsheet", web::get().to(tabsheet))
        .route("/exams/{id}/routine", web::get().to(routine))
        .route("/committees/{id}", web::get().to(committee))
        .route("/committees/{id}/return", web::post().to(return_committee))
        .route("/panel-sessions/{sid}/members", web::get().to(panel_members))
        .route("/applications/{id}/admit-card", web::get().to(admit_card));
}

async fn refs(pool: Db, _u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::refs(&pool).await?)
}
async fn flow_list(pool: Db, _u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::flow_list(&pool).await?)
}
async fn flow_detail(pool: Db, u: CurrentUser, id: web::Path<i64>) -> AppResult<HttpResponse> {
    ok(svc::flow_detail(&pool, &u, *id).await?)
}
async fn tabsheet(pool: Db, u: CurrentUser, id: web::Path<i64>) -> AppResult<HttpResponse> {
    ok(svc::tabsheet(&pool, &u, *id).await?)
}
async fn routine(pool: Db, u: CurrentUser, id: web::Path<i64>) -> AppResult<HttpResponse> {
    ok(svc::routine_doc(&pool, &u, *id).await?)
}
async fn committee(pool: Db, u: CurrentUser, id: web::Path<i64>) -> AppResult<HttpResponse> {
    ok(svc::committee_view(&pool, &u, *id).await?)
}
async fn return_committee(pool: Db, u: CurrentUser, id: web::Path<i64>, b: web::Json<NoteReq>) -> AppResult<HttpResponse> {
    ok(dean::return_committee(&pool, &u, *id, &b.note).await?)
}
async fn panel_members(pool: Db, u: CurrentUser, sid: web::Path<i64>, q: web::Query<PanelMembersQuery>) -> AppResult<HttpResponse> {
    ok(svc::panel_members(&pool, &u, *sid, &q).await?)
}
async fn admit_card(pool: Db, u: CurrentUser, id: web::Path<i64>) -> AppResult<HttpResponse> {
    ok(svc::admit_card(&pool, &u, *id).await?)
}
