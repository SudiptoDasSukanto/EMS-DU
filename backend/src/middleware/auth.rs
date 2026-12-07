//! Authentication: `CurrentUser` is an Actix extractor. Any handler that takes a
//! `CurrentUser` argument requires a valid `Authorization: Bearer <token>` header.
//! Role checks are the `require_*` helpers on `CurrentUser`.

use std::{future::Future, pin::Pin};

use actix_web::{dev::Payload, http::header::AUTHORIZATION, web, FromRequest, HttpRequest};
use sqlx::PgPool;

use crate::{
    config::Config,
    models::CurrentUser,
    repository,
    utils::{jwt, AppError, AppResult},
};

impl FromRequest for CurrentUser {
    type Error = AppError;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let pool = req.app_data::<web::Data<PgPool>>().cloned();
        let cfg = req.app_data::<web::Data<Config>>().cloned();
        let token = req
            .headers()
            .get(AUTHORIZATION)
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
            .map(|t| t.trim().to_string());

        Box::pin(async move {
            let (pool, cfg) = match (pool, cfg) {
                (Some(p), Some(c)) => (p, c),
                _ => return Err(AppError::Internal("app data missing".into())),
            };
            let token = token.ok_or(AppError::Unauthorized)?;
            let claims = jwt::verify(&token, &cfg.jwt_secret).ok_or(AppError::Unauthorized)?;
            repository::users::find_current(pool.get_ref(), claims.sub)
                .await?
                .ok_or(AppError::Unauthorized)
        })
    }
}

fn deny<T>() -> AppResult<T> {
    Err(crate::utils::forbidden())
}

impl CurrentUser {
    /// Department chairman office → its department id.
    pub fn require_department(&self) -> AppResult<i64> {
        match (self.role.as_str(), self.department_id) {
            ("department", Some(d)) => Ok(d),
            _ => deny(),
        }
    }
    /// Dean → faculty id.
    pub fn require_dean(&self) -> AppResult<i64> {
        match (self.role.as_str(), self.faculty_id) {
            ("dean", Some(f)) => Ok(f),
            _ => deny(),
        }
    }
    pub fn require_eco(&self) -> AppResult<()> {
        if self.role == "eco" { Ok(()) } else { deny() }
    }
    /// Teacher → teacher id.
    pub fn require_teacher(&self) -> AppResult<i64> {
        match (self.role.as_str(), self.teacher_id) {
            ("teacher", Some(t)) => Ok(t),
            _ => deny(),
        }
    }
    /// Hall provost office → hall id.
    pub fn require_hall(&self) -> AppResult<i64> {
        match (self.role.as_str(), self.hall_id) {
            ("hall", Some(h)) => Ok(h),
            _ => deny(),
        }
    }
    /// Student → student id.
    pub fn require_student(&self) -> AppResult<i64> {
        match (self.role.as_str(), self.student_id) {
            ("student", Some(s)) => Ok(s),
            _ => deny(),
        }
    }
}
