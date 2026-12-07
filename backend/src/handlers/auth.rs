use actix_web::{web, HttpResponse};
use serde_json::json;

use super::{ok, Db};
use crate::{
    config::Config,
    db,
    models::*,
    services::{self, auth as svc},
    utils::{AppError, AppResult},
};

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(health))
        .route("/config", web::get().to(config))
        .route("/auth/users", web::get().to(users))
        .route("/auth/login", web::post().to(login))
        .route("/auth/switch", web::post().to(switch))
        .route("/auth/me", web::get().to(me))
        .route("/admin/reset", web::post().to(reset));
}

async fn health(pool: Db) -> AppResult<HttpResponse> {
    sqlx::query("SELECT 1").execute(pool.get_ref()).await?;
    ok(json!({ "status": "ok" }))
}

async fn config(cfg: web::Data<Config>) -> AppResult<HttpResponse> {
    ok(json!({ "demo_mode": cfg.demo_mode }))
}

/// Demo user switcher list (demo mode only).
async fn users(pool: Db, cfg: web::Data<Config>) -> AppResult<HttpResponse> {
    if !cfg.demo_mode {
        return Err(AppError::Forbidden("Only available in demo mode".into()));
    }
    ok(svc::list_users(&pool).await?)
}

async fn login(pool: Db, cfg: web::Data<Config>, body: web::Json<LoginReq>) -> AppResult<HttpResponse> {
    ok(svc::login(&pool, &cfg, &body).await?)
}

async fn switch(pool: Db, cfg: web::Data<Config>, body: web::Json<SwitchUserReq>) -> AppResult<HttpResponse> {
    ok(svc::switch_user(&pool, &cfg, body.user_id).await?)
}

async fn me(pool: Db, cfg: web::Data<Config>, user: CurrentUser) -> AppResult<HttpResponse> {
    ok(svc::me(&pool, &cfg, &user).await?)
}

/// Demo mode: restore the original test data ("Reset data" button).
async fn reset(pool: Db, cfg: web::Data<Config>, _user: CurrentUser) -> AppResult<HttpResponse> {
    if !cfg.demo_mode {
        return Err(AppError::Forbidden("Only available in demo mode".into()));
    }
    db::reset(&pool).await?;
    ok(services::ok_msg("Test data restored"))
}
