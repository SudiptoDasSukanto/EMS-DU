//! /api/teacher/* – course teacher, script examiner, tabulator, invigilator.

use actix_web::{web, HttpResponse};

use super::{ok, Db};
use crate::{models::*, services::teacher as svc, utils::AppResult};

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/dashboard", web::get().to(dashboard))
        .route("/courses", web::get().to(courses))
        .route("/marks/{exam}/{course}", web::get().to(marks_page))
        .route("/marks/{exam}/{course}", web::post().to(save_marks))
        .route("/chair", web::get().to(chair_list))
        .route("/scripts", web::get().to(my_scripts))
        .route("/scripts/{id}", web::get().to(script_page))
        .route("/scripts/{id}", web::post().to(save_scripts))
        .route("/tabulator", web::get().to(tabulator))
        .route("/invigilation", web::get().to(invigilation));
}

async fn dashboard(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::dashboard(&pool, u.require_teacher()?).await?)
}
async fn courses(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::courses(&pool, u.require_teacher()?).await?)
}
async fn marks_page(pool: Db, u: CurrentUser, p: web::Path<(i64, i64)>, q: web::Query<ProviderQuery>) -> AppResult<HttpResponse> {
    ok(svc::marks_page(&pool, u.require_teacher()?, p.0, p.1, &q.provider).await?)
}
async fn save_marks(pool: Db, u: CurrentUser, p: web::Path<(i64, i64)>, b: web::Json<SaveMarksReq>) -> AppResult<HttpResponse> {
    ok(svc::save_marks(&pool, u.require_teacher()?, p.0, p.1, &b).await?)
}
async fn chair_list(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::chair_list(&pool, u.require_teacher()?).await?)
}
async fn my_scripts(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::my_scripts(&pool, u.require_teacher()?).await?)
}
async fn script_page(pool: Db, u: CurrentUser, id: web::Path<i64>) -> AppResult<HttpResponse> {
    ok(svc::script_page(&pool, u.require_teacher()?, *id).await?)
}
async fn save_scripts(pool: Db, u: CurrentUser, id: web::Path<i64>, b: web::Json<SaveScriptsReq>) -> AppResult<HttpResponse> {
    ok(svc::save_scripts(&pool, u.require_teacher()?, *id, &b).await?)
}
async fn tabulator(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::tabulator_duties(&pool, u.require_teacher()?).await?)
}
async fn invigilation(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::invigilation(&pool, u.require_teacher()?).await?)
}
