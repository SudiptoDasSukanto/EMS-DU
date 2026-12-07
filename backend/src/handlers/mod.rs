//! HTTP layer. All routes live under `/api`. See docs/API.md for the full list.

pub mod auth;
pub mod chair;
pub mod common;
pub mod dean;
pub mod department;
pub mod eco;
pub mod hall;
pub mod student;
pub mod teacher;

use actix_web::{error::JsonPayloadError, web, HttpRequest, HttpResponse};
use serde::Serialize;
use sqlx::PgPool;

use crate::utils::{AppError, AppResult};

pub type Db = web::Data<PgPool>;

pub fn ok(v: impl Serialize) -> AppResult<HttpResponse> {
    Ok(HttpResponse::Ok().json(v))
}

/// Bad JSON bodies are answered with the same `{ "error": ... }` shape as every other error.
pub fn json_config() -> web::JsonConfig {
    web::JsonConfig::default().limit(1 << 20).error_handler(|err: JsonPayloadError, _req: &HttpRequest| {
        AppError::BadRequest(format!("Invalid request body: {err}")).into()
    })
}

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .configure(auth::routes)
            .configure(common::routes)
            .service(web::scope("/dept").configure(department::routes))
            .service(web::scope("/dean").configure(dean::routes))
            .service(web::scope("/eco").configure(eco::routes))
            .service(web::scope("/teacher").configure(teacher::routes))
            .service(web::scope("/chair/{exam_id}").configure(chair::routes))
            .service(web::scope("/hall").configure(hall::routes))
            .service(web::scope("/student").configure(student::routes)),
    )
    .default_service(web::to(|| async { HttpResponse::NotFound().json(serde_json::json!({ "error": "Not found" })) }));
}
