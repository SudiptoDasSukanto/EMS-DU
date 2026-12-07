//! /api/dept/* – Department Chairman office.

use actix_web::{web, HttpResponse};

use super::{ok, Db};
use crate::{models::*, services::department as svc, utils::AppResult};

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/dashboard", web::get().to(dashboard))
        .route("/operations", web::get().to(operations))
        .route("/operations", web::post().to(create_operation))
        .route("/operations/{id}", web::get().to(operation))
        .route("/operations/{id}/courses", web::post().to(add_course))
        .route("/operations/{id}/students", web::post().to(add_student))
        .route("/courses/{id}", web::patch().to(set_course_teacher))
        .route("/courses/{id}", web::delete().to(delete_course))
        .route("/students/{id}", web::patch().to(set_attendance))
        .route("/students/{id}", web::delete().to(delete_student))
        .route("/panel", web::get().to(panel_sessions))
        .route("/panel/{sid}", web::get().to(panel_detail))
        .route("/panel/{sid}/members", web::post().to(add_panel_member))
        .route("/panel/{sid}/external", web::post().to(new_external))
        .route("/panel/{sid}/submit", web::post().to(submit_panel))
        .route("/panel-members/{id}", web::delete().to(delete_panel_member))
        .route("/exams", web::get().to(exams))
        .route("/exams", web::post().to(create_exam))
        .route("/exams/{id}/accept-all", web::post().to(accept_all))
        .route("/committee/{id}", web::get().to(committee))
        .route("/committee/{id}/members", web::post().to(add_member))
        .route("/committee/{id}/forward", web::post().to(forward))
        .route("/committee-members/{id}", web::delete().to(delete_member))
        .route("/form-fillup", web::get().to(form_fillup))
        .route("/applications/{id}/decision", web::post().to(decide));
}

type P = web::Path<i64>;

async fn dashboard(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::dashboard(&pool, u.require_department()?).await?)
}
async fn operations(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::operations(&pool, u.require_department()?).await?)
}
async fn create_operation(pool: Db, u: CurrentUser, b: web::Json<NewOperationReq>) -> AppResult<HttpResponse> {
    ok(svc::create_operation(&pool, u.require_department()?, &b).await?)
}
async fn operation(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    ok(svc::operation_detail(&pool, u.require_department()?, *id).await?)
}
async fn add_course(pool: Db, u: CurrentUser, id: P, b: web::Json<NewCourseReq>) -> AppResult<HttpResponse> {
    ok(svc::add_course(&pool, u.require_department()?, *id, &b).await?)
}
async fn add_student(pool: Db, u: CurrentUser, id: P, b: web::Json<NewStudentReq>) -> AppResult<HttpResponse> {
    ok(svc::add_student(&pool, u.require_department()?, *id, &b).await?)
}
async fn set_course_teacher(pool: Db, u: CurrentUser, id: P, b: web::Json<CourseTeacherReq>) -> AppResult<HttpResponse> {
    ok(svc::set_course_teacher(&pool, u.require_department()?, *id, b.teacher_id).await?)
}
async fn delete_course(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    ok(svc::delete_course(&pool, u.require_department()?, *id).await?)
}
async fn set_attendance(pool: Db, u: CurrentUser, id: P, b: web::Json<AttendanceReq>) -> AppResult<HttpResponse> {
    ok(svc::set_attendance(&pool, u.require_department()?, *id, b.attendance).await?)
}
async fn delete_student(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    ok(svc::delete_student(&pool, u.require_department()?, *id).await?)
}
async fn panel_sessions(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::panel_sessions(&pool, u.require_department()?).await?)
}
async fn panel_detail(pool: Db, u: CurrentUser, sid: P) -> AppResult<HttpResponse> {
    ok(svc::panel_detail(&pool, u.require_department()?, *sid).await?)
}
async fn add_panel_member(pool: Db, u: CurrentUser, sid: P, b: web::Json<PanelMemberReq>) -> AppResult<HttpResponse> {
    ok(svc::add_panel_member(&pool, u.require_department()?, *sid, b.teacher_id).await?)
}
async fn new_external(pool: Db, u: CurrentUser, sid: P, b: web::Json<NewExternalReq>) -> AppResult<HttpResponse> {
    ok(svc::new_external(&pool, u.require_department()?, *sid, &b).await?)
}
async fn submit_panel(pool: Db, u: CurrentUser, sid: P) -> AppResult<HttpResponse> {
    ok(svc::submit_panel(&pool, u.require_department()?, *sid).await?)
}
async fn delete_panel_member(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    ok(svc::delete_panel_member(&pool, u.require_department()?, *id).await?)
}
async fn exams(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::exams(&pool, u.require_department()?).await?)
}
async fn create_exam(pool: Db, u: CurrentUser, b: web::Json<NewExamReq>) -> AppResult<HttpResponse> {
    ok(svc::create_exam(&pool, &u, u.require_department()?, b.operation_id).await?)
}
async fn accept_all(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    ok(svc::accept_all(&pool, u.require_department()?, *id).await?)
}
async fn committee(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    ok(svc::committee(&pool, u.require_department()?, *id).await?)
}
async fn add_member(pool: Db, u: CurrentUser, id: P, b: web::Json<CommitteeMemberReq>) -> AppResult<HttpResponse> {
    ok(svc::add_committee_member(&pool, u.require_department()?, *id, &b).await?)
}
async fn forward(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    ok(svc::forward_committee(&pool, &u, u.require_department()?, *id).await?)
}
async fn delete_member(pool: Db, u: CurrentUser, id: P) -> AppResult<HttpResponse> {
    ok(svc::delete_committee_member(&pool, u.require_department()?, *id).await?)
}
async fn form_fillup(pool: Db, u: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::form_fillup(&pool, u.require_department()?).await?)
}
async fn decide(pool: Db, u: CurrentUser, id: P, b: web::Json<StatusReq>) -> AppResult<HttpResponse> {
    ok(svc::decide(&pool, u.require_department()?, *id, &b.status).await?)
}
