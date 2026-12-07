pub mod error;
pub mod jwt;

use chrono::{Datelike, NaiveDate};

pub use error::{bad, forbidden, not_found, AppError, AppResult};

/// Today's local date (all workflow dates are plain dates).
pub fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

/// "06 Dec 2026" – same format as the prototype's fmtDate (en-GB).
pub fn fmt_date(d: Option<NaiveDate>) -> String {
    match d {
        Some(d) => d.format("%d %b %Y").to_string(),
        None => "—".into(),
    }
}

/// "December, 2026"
pub fn month_year(d: NaiveDate) -> String {
    const M: [&str; 12] = [
        "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
    ];
    format!("{}, {}", M[d.month0() as usize], d.year())
}

/// Human label of a status code (same table as the prototype's LABELS).
pub fn label(s: &str) -> &str {
    match s {
        "Pending" => "Pending",
        "Not_Created" => "Not Created",
        "Forwarded_to_Dean" => "With Dean",
        "Dean_Approved" => "With Academic Committee",
        "AC_Approved" => "With ECO",
        "Approved" => "Approved",
        "Returned" => "Returned",
        "Draft" => "Draft",
        "Approval_Pending" => "Approval Pending (ECO)",
        "Initiated" => "Initiated (ECO approval pending)",
        "Completed" => "Completed",
        "Open" => "Open",
        "Closed" => "Closed",
        "Not_Ready" => "Not Ready",
        "Tabulated" => "Submitted to ECO",
        "Published" => "Published",
        "Submitted" => "Submitted",
        "Forwarded" => "Forwarded",
        "New" => "New",
        "HandedOver" => "Scripts Handed Over",
        "Drafted" => "Drafted",
        "Finalized" => "Finalized",
        "Collegiate" => "Collegiate",
        "Non_Collegiate" => "Non-collegiate",
        "Dis_Collegiate" => "Dis-collegiate",
        "Rejected" => "Rejected",
        "Paid" => "Fee Paid",
        "Not_Required" => "No fee",
        "Due" => "Fee Due",
        other => other,
    }
}

/// Parses "YYYY-MM-DD".
pub fn parse_date(s: &str, field: &str) -> AppResult<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").map_err(|_| AppError::BadRequest(format!("{field}: invalid date")))
}

pub fn required(s: &str, field: &str) -> AppResult<String> {
    let t = s.trim();
    if t.is_empty() {
        return bad(format!("{field} is required"));
    }
    Ok(t.to_string())
}
