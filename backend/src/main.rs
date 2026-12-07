//! EMS – Exam Management System backend (Actix Web + PostgreSQL).
//!
//! Layers (one folder each):
//!   handlers   -> HTTP routes (thin: auth check, parse, call a service, return JSON)
//!   services   -> business rules + view building (flow tracker, tabulation, eligibility …)
//!   repository -> database access (executes the SQL in `schema`)
//!   schema     -> SQL text
//!   models     -> row structs and request/response DTOs
//!   middleware -> authentication extractor, request logging
//!   config, db, utils

mod config;
mod db;
mod handlers;
mod middleware;
mod models;
mod repository;
mod schema;
mod services;
mod utils;

use actix_cors::Cors;
use actix_web::{web, App, HttpServer};

use crate::config::Config;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info,sqlx=warn"));

    let cfg = Config::from_env();
    let pool = db::connect(&cfg.database_url).await.unwrap_or_else(|e| {
        eprintln!("Cannot connect to PostgreSQL at DATABASE_URL: {e}");
        std::process::exit(1);
    });
    if cfg.run_migrations {
        db::migrate(&pool).await.unwrap_or_else(|e| {
            eprintln!("Migration failed: {e}");
            std::process::exit(1);
        });
        log::info!("database migrations are up to date");
    }

    let addr = (cfg.host.clone(), cfg.port);
    log::info!("EMS API listening on http://{}:{} (demo mode: {})", cfg.host, cfg.port, cfg.demo_mode);

    let pool_data = web::Data::new(pool);
    let cfg_data = web::Data::new(cfg);

    HttpServer::new(move || {
        let origin = cfg_data.cors_origin.clone();
        let cors = Cors::default()
            .allowed_origin(&origin)
            .allowed_methods(vec!["GET", "POST", "PUT", "PATCH", "DELETE"])
            .allow_any_header()
            .max_age(3600);
        App::new()
            .app_data(pool_data.clone())
            .app_data(cfg_data.clone())
            .app_data(handlers::json_config())
            .wrap(cors)
            .wrap(middleware::logging::request_logger())
            .configure(handlers::routes)
    })
    .bind(addr)?
    .run()
    .await
}
