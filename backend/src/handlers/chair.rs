//! /api/chair/{exam_id}/* – exam committee chairman tasks (approved committee only).

use actix_web::{web, HttpResponse};

use super::{ok, Db};
use crate::{models::*, services::teacher as svc, utils::AppResult};

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("", web::get().to(overview))
        .route("/routine", web::get().to(routine))
        .route("/routine", web::post().to(save_routine))
        .route("/routine/change-request", web::post().to(change_request))
        .route("/form-fillup/initiate", web::post().to(initiate_ff))
        .route("/invigilators", web::get().to(invigilators))
        .route("/invigilators", web::post().to(add_invigilator))
        .route("/invigilators/{iid}/chief", web::post().to(make_chief))
        .route("/invigilators/{iid}", web::delete().to(delete_invigilator))
        .route("/tabulators", web::get().to(tabulators))
        .route("/tabulators", web::post().to(add_tabulator))
        .route("/tabulators/{mid}", web::delete().to(delete_tabulator))
        .route("/examiners", web::get().to(examiners))
        .route("/examiners", web::put().to(save_examiners))
        .route("/templates", web::get().to(templates))
        .route("/templates/{course}", web::put().to(save_template))
        .route("/ie", web::get().to(ie))
        .route("/ie", web::post().to(set_ie))
        .route("/scripts", web::get().to(scripts))
        .route("/topsheets/{tid}/handover", web::post().to(hand_over))
        .route("/tabsheet", web::get().to(tabsheet))
        .route("/submit-result", web::post().to(submit_result));
}

type E = web::Path<i64>;
type E2 = web::Path<(i64, i64)>;

async fn overview(pool: Db, u: CurrentUser, id: E) -> AppResult<HttpResponse> {
    ok(svc::chair_overview(&pool, u.require_teacher()?, *id).await?)
}
async fn routine(pool: Db, u: CurrentUser, id: E) -> AppResult<HttpResponse> {
    ok(svc::routine(&pool, u.require_teacher()?, *id).await?)
}
async fn save_routine(pool: Db, u: CurrentUser, id: E, b: web::Json<ChairRoutineReq>) -> AppResult<HttpResponse> {
    ok(svc::save_routine(&pool, &u, u.require_teacher()?, *id, &b).await?)
}
async fn change_request(pool: Db, u: CurrentUser, id: E) -> AppResult<HttpResponse> {
    ok(svc::routine_change_request(&pool, &u, u.require_teacher()?, *id).await?)
}
async fn initiate_ff(pool: Db, u: CurrentUser, id: E) -> AppResult<HttpResponse> {
    ok(svc::initiate_ff(&pool, &u, u.require_teacher()?, *id).await?)
}
async fn invigilators(pool: Db, u: CurrentUser, id: E) -> AppResult<HttpResponse> {
    ok(svc::invigilators(&pool, u.require_teacher()?, *id).await?)
}
async fn add_invigilator(pool: Db, u: CurrentUser, id: E, b: web::Json<InvigilatorReq>) -> AppResult<HttpResponse> {
    ok(svc::add_invigilator(&pool, u.require_teacher()?, *id, &b).await?)
}
async fn make_chief(pool: Db, u: CurrentUser, p: E2) -> AppResult<HttpResponse> {
    ok(svc::make_chief(&pool, u.require_teacher()?, p.0, p.1).await?)
}
async fn delete_invigilator(pool: Db, u: CurrentUser, p: E2) -> AppResult<HttpResponse> {
    ok(svc::delete_invigilator(&pool, u.require_teacher()?, p.0, p.1).await?)
}
async fn tabulators(pool: Db, u: CurrentUser, id: E) -> AppResult<HttpResponse> {
    ok(svc::tabulators(&pool, u.require_teacher()?, *id).await?)
}
async fn add_tabulator(pool: Db, u: CurrentUser, id: E, b: web::Json<TeacherReq>) -> AppResult<HttpResponse> {
    ok(svc::add_tabulator(&pool, &u, u.require_teacher()?, *id, b.teacher_id).await?)
}
async fn delete_tabulator(pool: Db, u: CurrentUser, p: E2) -> AppResult<HttpResponse> {
    ok(svc::delete_tabulator(&pool, u.require_teacher()?, p.0, p.1).await?)
}
async fn examiners(pool: Db, u: CurrentUser, id: E) -> AppResult<HttpResponse> {
    ok(svc::examiners(&pool, u.require_teacher()?, *id).await?)
}
async fn save_examiners(pool: Db, u: CurrentUser, id: E, b: web::Json<ExaminersReq>) -> AppResult<HttpResponse> {
    ok(svc::save_examiners(&pool, u.require_teacher()?, *id, &b).await?)
}
async fn templates(pool: Db, u: CurrentUser, id: E) -> AppResult<HttpResponse> {
    ok(svc::templates(&pool, u.require_teacher()?, *id).await?)
}
async fn save_template(pool: Db, u: CurrentUser, p: E2, b: web::Json<TemplateReq>) -> AppResult<HttpResponse> {
    ok(svc::save_template(&pool, &u, u.require_teacher()?, p.0, p.1, &b).await?)
}
async fn ie(pool: Db, u: CurrentUser, id: E) -> AppResult<HttpResponse> {
    ok(svc::ie(&pool, u.require_teacher()?, *id).await?)
}
async fn set_ie(pool: Db, u: CurrentUser, id: E, b: web::Json<IeWindowReq>) -> AppResult<HttpResponse> {
    ok(svc::set_ie(&pool, &u, u.require_teacher()?, *id, &b).await?)
}
async fn scripts(pool: Db, u: CurrentUser, id: E) -> AppResult<HttpResponse> {
    ok(svc::scripts_status(&pool, u.require_teacher()?, *id).await?)
}
async fn hand_over(pool: Db, u: CurrentUser, p: E2) -> AppResult<HttpResponse> {
    ok(svc::hand_over(&pool, u.require_teacher()?, p.0, p.1).await?)
}
async fn tabsheet(pool: Db, u: CurrentUser, id: E) -> AppResult<HttpResponse> {
    ok(svc::chair_tabsheet(&pool, u.require_teacher()?, *id).await?)
}
async fn submit_result(pool: Db, u: CurrentUser, id: E) -> AppResult<HttpResponse> {
    ok(svc::submit_result(&pool, &u, u.require_teacher()?, *id).await?)
}
