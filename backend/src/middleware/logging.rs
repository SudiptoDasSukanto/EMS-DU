//! Access log: client, request line, status, size, duration.

use actix_web::middleware::Logger;

pub fn request_logger() -> Logger {
    Logger::new(r#"%a "%r" %s %b %Dms"#)
}
