//! Login, demo user switch, "who am I" and the teacher duty list that drives the menu.

use serde_json::{json, Value};
use sqlx::PgPool;

use crate::{
    config::Config,
    models::*,
    repository,
    utils::{jwt, AppError, AppResult},
};

fn issue(cfg: &Config, user_id: i64, role: &str) -> String {
    let claims = jwt::Claims {
        sub: user_id,
        role: role.to_string(),
        exp: chrono::Utc::now().timestamp() + cfg.jwt_ttl_hours * 3600,
    };
    jwt::sign(&claims, &cfg.jwt_secret)
}

pub async fn login(pool: &PgPool, cfg: &Config, req: &LoginReq) -> AppResult<Value> {
    let invalid = || AppError::BadRequest("Wrong username or password".into());
    let (id, hash) = repository::users::password_hash(pool, req.username.trim()).await?.ok_or_else(invalid)?;
    if !bcrypt::verify(&req.password, &hash).unwrap_or(false) {
        return Err(invalid());
    }
    let user = repository::users::find_current(pool, id).await?.ok_or_else(invalid)?;
    Ok(json!({ "token": issue(cfg, user.id, &user.role), "user": user }))
}

/// Demo mode only: sign in as any user without a password ("Simulate as").
pub async fn switch_user(pool: &PgPool, cfg: &Config, user_id: i64) -> AppResult<Value> {
    if !cfg.demo_mode {
        return Err(AppError::Forbidden("User switching is only available in demo mode".into()));
    }
    let user = repository::users::find_current(pool, user_id).await?.ok_or_else(|| crate::utils::not_found("User"))?;
    Ok(json!({ "token": issue(cfg, user.id, &user.role), "user": user }))
}

pub async fn list_users(pool: &PgPool) -> AppResult<Vec<UserListItem>> {
    repository::users::list(pool).await
}

#[derive(Debug, serde::Serialize, Default)]
pub struct Duties {
    pub chair: Vec<i64>,
    pub tab: Vec<i64>,
    pub scripts: Vec<Topsheet>,
    pub courses: Vec<Course>,
    pub invig: Vec<Invigilator>,
}

/// Everything a teacher has to do (chairman, tabulator, script examiner, course teacher, invigilator).
pub async fn duties(pool: &PgPool, teacher: i64) -> AppResult<Duties> {
    Ok(Duties {
        chair: repository::exams::chair_ids(pool, teacher).await?,
        tab: repository::exams::tabulator_ids(pool, teacher).await?,
        scripts: repository::exams::topsheets_of_teacher(pool, teacher).await?,
        courses: repository::operations::courses_of_teacher_with_exam(pool, teacher).await?,
        invig: repository::exams::invigilators_of_teacher(pool, teacher).await?,
    })
}

pub async fn me(pool: &PgPool, cfg: &Config, user: &CurrentUser) -> AppResult<Value> {
    let d = match user.teacher_id {
        Some(t) if user.role == "teacher" => Some(duties(pool, t).await?),
        _ => None,
    };
    let role_tag = match user.role.as_str() {
        "department" => "Department Chairman",
        "teacher" if d.as_ref().map_or(false, |d| !d.chair.is_empty()) => "Teacher · Exam Committee Chairman",
        "teacher" => "Teachers",
        "dean" => "Dean",
        "eco" => "Exam Controller Office",
        "hall" => "Hall",
        "student" => "Students",
        _ => "",
    };
    Ok(json!({
        "user": user,
        "role_tag": role_tag,
        "demo_mode": cfg.demo_mode,
        "duties": d.map(|d| json!({
            "chair": d.chair.len(), "tab": d.tab.len(), "scripts": d.scripts.len(),
            "courses": d.courses.len(), "invig": d.invig.len(),
        })),
    }))
}
